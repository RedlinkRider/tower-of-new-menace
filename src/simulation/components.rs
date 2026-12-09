use glam::Vec2;
use shipyard::{EntityId, Get, IntoIter, View, ViewMut, World};

/// Marks the entity that receives the user's control input.
#[derive(shipyard::Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlayerControlled;

/// Marks an entity that can own any number of inventory slots.
#[derive(shipyard::Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Inventory;

/// Marks an entity that can own equipment slots for worn items.
#[derive(shipyard::Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct EquipmentSlots;

/// Identifies the purpose of a slot entity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlotKind {
    /// A slot belonging to an inventory.
    Inventory,
    /// A slot used to hold an item in a hand.
    Hand,
    /// A slot used to wear or equip an item.
    Equipment,
}

/// Stores the owner, purpose, and optional item for one slot entity.
///
/// Create slots with [`create_slot`] and change their contents with
/// [`put_item_in_slot`] or [`take_item_from_slot`].
#[derive(shipyard::Component, Debug, PartialEq, Eq)]
pub struct Slot {
    owner: EntityId,
    kind: SlotKind,
    item: Option<EntityId>,
}

/// Marks a slot whose contents cannot be removed.
#[derive(shipyard::Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct BoltedSlot;

impl Slot {
    /// Returns the entity that owns this slot.
    pub const fn owner(&self) -> EntityId {
        self.owner
    }

    /// Returns how this slot is used.
    pub const fn kind(&self) -> SlotKind {
        self.kind
    }

    /// Returns the item occupying this slot, if any.
    pub const fn item(&self) -> Option<EntityId> {
        self.item
    }
}

/// Marks an entity whose item can be picked up and stored in a slot.
#[derive(shipyard::Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Carryable;

/// Marks a carryable item that can be placed in an equipment slot.
#[derive(shipyard::Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Wearable;

/// Reports why a slot operation could not be completed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlotError {
    /// A required Shipyard storage is currently borrowed.
    StorageBorrowConflict,
    /// The owner lacks the component required for this slot kind.
    OwnerCannotHaveSlot,
    /// The owner already has its maximum number of hand slots.
    HandSlotCapacityReached,
    /// The requested slot entity has no `Slot` component.
    SlotNotFound,
    /// The item entity does not have `Carryable`.
    ItemNotCarryable,
    /// Equipment slots require an item with `Wearable`.
    ItemNotWearable,
    /// The slot already contains an item.
    SlotOccupied,
    /// The item is already stored in another slot.
    ItemAlreadySlotted,
    /// The slot is empty.
    SlotEmpty,
    /// The slot is bolted and its contents cannot be removed.
    SlotBolted,
}

/// Creates a slot entity owned by an entity with the matching capability.
pub fn create_slot(
    world: &mut World,
    owner: EntityId,
    kind: SlotKind,
) -> Result<EntityId, SlotError> {
    let (inventories, hands, equipment, slots) = world
        .borrow::<(
            Option<View<Inventory>>,
            Option<View<HandSlots>>,
            Option<View<EquipmentSlots>>,
            Option<View<Slot>>,
        )>()
        .map_err(|_| SlotError::StorageBorrowConflict)?;

    match kind {
        SlotKind::Inventory
            if inventories
                .as_ref()
                .and_then(|view| view.get(owner).ok())
                .is_none() =>
        {
            return Err(SlotError::OwnerCannotHaveSlot);
        }
        SlotKind::Hand => {
            let Some(hand_slots) = hands.as_ref().and_then(|view| view.get(owner).ok()) else {
                return Err(SlotError::OwnerCannotHaveSlot);
            };
            let existing_slots = slots
                .as_ref()
                .into_iter()
                .flat_map(|view| view.iter())
                .filter(|slot| slot.owner == owner && slot.kind == SlotKind::Hand)
                .count();
            if existing_slots >= usize::from(hand_slots.slot_count) {
                return Err(SlotError::HandSlotCapacityReached);
            }
        }
        SlotKind::Equipment
            if equipment
                .as_ref()
                .and_then(|view| view.get(owner).ok())
                .is_none() =>
        {
            return Err(SlotError::OwnerCannotHaveSlot);
        }
        SlotKind::Inventory | SlotKind::Equipment => {}
    }

    drop((inventories, hands, equipment, slots));
    Ok(world.add_entity(Slot {
        owner,
        kind,
        item: None,
    }))
}

/// Places a carryable item into an empty slot, enforcing equipment eligibility.
pub fn put_item_in_slot(
    world: &World,
    slot_entity: EntityId,
    item_entity: EntityId,
) -> Result<(), SlotError> {
    let (slots, carryable, wearable) = world
        .borrow::<(
            Option<ViewMut<Slot>>,
            Option<View<Carryable>>,
            Option<View<Wearable>>,
        )>()
        .map_err(|_| SlotError::StorageBorrowConflict)?;
    let Some(mut slots) = slots else {
        return Err(SlotError::SlotNotFound);
    };

    if carryable
        .as_ref()
        .and_then(|view| view.get(item_entity).ok())
        .is_none()
    {
        return Err(SlotError::ItemNotCarryable);
    }

    let (kind, occupied) = {
        let slot = (&slots)
            .get(slot_entity)
            .map_err(|_| SlotError::SlotNotFound)?;
        (slot.kind, slot.item.is_some())
    };
    if occupied {
        return Err(SlotError::SlotOccupied);
    }
    if kind == SlotKind::Equipment
        && wearable
            .as_ref()
            .and_then(|view| view.get(item_entity).ok())
            .is_none()
    {
        return Err(SlotError::ItemNotWearable);
    }
    if slots.iter().any(|slot| slot.item == Some(item_entity)) {
        return Err(SlotError::ItemAlreadySlotted);
    }

    let mut slot = (&mut slots)
        .get(slot_entity)
        .map_err(|_| SlotError::SlotNotFound)?;
    slot.item = Some(item_entity);
    Ok(())
}

/// Removes and returns the item in a slot.
pub fn take_item_from_slot(world: &World, slot_entity: EntityId) -> Result<EntityId, SlotError> {
    let (slots, bolted_slots) = world
        .borrow::<(Option<ViewMut<Slot>>, Option<View<BoltedSlot>>)>()
        .map_err(|_| SlotError::StorageBorrowConflict)?;
    let Some(mut slots) = slots else {
        return Err(SlotError::SlotNotFound);
    };
    if (&slots).get(slot_entity).is_err() {
        return Err(SlotError::SlotNotFound);
    }
    if bolted_slots
        .as_ref()
        .and_then(|view| view.get(slot_entity).ok())
        .is_some()
    {
        return Err(SlotError::SlotBolted);
    }
    let mut slot = (&mut slots)
        .get(slot_entity)
        .map_err(|_| SlotError::SlotNotFound)?;
    slot.item.take().ok_or(SlotError::SlotEmpty)
}

/// Stores the number of hand slots available to an entity, from 0 to 255.
#[derive(shipyard::Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct HandSlots {
    /// Number of hand slots owned by this entity.
    pub slot_count: u8,
}

/// Stores a continuous position in 2D world coordinates.
#[derive(shipyard::Component, Debug, Clone, Copy, PartialEq)]
pub struct Position2D(pub Vec2);

/// Stores movement speed in world units per second.
#[derive(shipyard::Component, Debug, Clone, Copy, PartialEq)]
pub struct MovementSpeed(f32);

impl MovementSpeed {
    /// Creates a speed when its value is finite and nonnegative.
    pub fn new(world_units_per_second: f32) -> Option<Self> {
        (world_units_per_second.is_finite() && world_units_per_second >= 0.0)
            .then_some(Self(world_units_per_second))
    }

    /// Returns this speed in world units per second.
    pub const fn world_units_per_second(self) -> f32 {
        self.0
    }
}

/// Adds a user-controlled player entity to the Shipyard world.
pub fn spawn_player(world: &mut World, position: Vec2, movement_speed: MovementSpeed) -> EntityId {
    world.add_entity((PlayerControlled, Position2D(position), movement_speed))
}
