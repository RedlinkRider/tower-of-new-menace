use std::collections::HashSet;

use glam::Vec2;
use shipyard::{EntitiesView, EntityId, Get, IntoIter, View, ViewMut, World};

/// Marks the entity that receives the user's control input.
#[derive(shipyard::Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlayerControlled;

/// Marks an entity as a target for interactions.
#[derive(shipyard::Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Interactable;

/// Marks an entity that can own any number of inventory slots.
#[derive(shipyard::Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Inventory;

/// Marks an entity that can own equipment slots for worn items.
#[derive(shipyard::Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct EquipmentSlots;

/// Marks an entity that supports lock and unlock operations.
#[derive(shipyard::Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lockable;

/// Marks an entity that is currently locked.
#[derive(shipyard::Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Locked;

/// Marks an entity that supports open and close operations.
#[derive(shipyard::Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Openable;

/// Marks an entity that is currently open.
#[derive(shipyard::Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Open;

/// Identifies a key type shared by compatible keys and locks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct KeyId(pub u64);

/// Marks an item that can unlock a matching keyed object.
///
/// Add `Carryable` separately when the key should fit into slots.
#[derive(shipyard::Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Key {
    /// Identity checked by the lock.
    pub id: KeyId,
}

/// Requires a matching key identity to unlock a `Lockable` entity.
#[derive(shipyard::Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyedLock {
    /// Identity required by this lock.
    pub key_id: KeyId,
}

/// Keeps a slot accessible while its owner is locked.
#[derive(shipyard::Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct AvailableWhileLocked;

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
/// Slots granted by equipped items belong to the wearer only while equipped;
/// their contents stay with the item when it is unequipped.
#[derive(shipyard::Component, Debug, PartialEq, Eq)]
pub struct Slot {
    owner: EntityId,
    kind: SlotKind,
    item: Option<EntityId>,
    granted_by: Option<EntityId>,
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

    /// Returns the item that provides this slot, if any.
    pub const fn granted_by(&self) -> Option<EntityId> {
        self.granted_by
    }
}

fn collect_provided_slots(
    slots: &ViewMut<Slot>,
    provider: EntityId,
    current_owner: EntityId,
    visited: &mut HashSet<EntityId>,
    result: &mut Vec<(EntityId, SlotKind)>,
) {
    if !visited.insert(provider) {
        return;
    }

    let provided_slots = slots
        .iter()
        .with_id()
        .filter(|(_, slot)| slot.granted_by == Some(provider) && slot.owner == current_owner)
        .map(|(id, slot)| (id, slot.kind, slot.item))
        .collect::<Vec<_>>();
    for (slot_id, kind, item) in provided_slots {
        result.push((slot_id, kind));
        if kind == SlotKind::Equipment {
            if let Some(item) = item {
                collect_provided_slots(slots, item, current_owner, visited, result);
            }
        }
    }
}

/// Marks an entity whose item can be picked up and stored in a slot.
#[derive(shipyard::Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Carryable;

/// Marks a carryable item that can be placed in an equipment slot.
#[derive(shipyard::Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Wearable;

/// Declares the slot kinds this item grants to its wearer while equipped.
/// The generated slots and their contents return to the item on unequip.
#[derive(shipyard::Component, Debug, Clone, PartialEq, Eq)]
pub struct SlotExpansion {
    slot_kinds: Vec<SlotKind>,
}

impl SlotExpansion {
    /// Creates an expansion from the slot kinds it grants.
    pub fn new(slot_kinds: Vec<SlotKind>) -> Self {
        Self { slot_kinds }
    }

    /// Returns the kinds of slots this item grants.
    pub fn slot_kinds(&self) -> &[SlotKind] {
        &self.slot_kinds
    }
}

/// Reports why a lock or unlock operation could not be completed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LockError {
    /// A required Shipyard storage is currently borrowed.
    StorageBorrowConflict,
    /// The entity does not have `Lockable`.
    NotLockable,
    /// The entity is already locked.
    AlreadyLocked,
    /// The entity is not locked.
    NotLocked,
    /// The entity requires a key.
    KeyRequired,
    /// The entity does not have a keyed lock.
    NotKeyed,
    /// The supplied entity does not have `Key`.
    NotAKey,
    /// The key does not match the lock.
    WrongKey,
}

/// Locks an entity with `Lockable`.
pub fn lock_object(world: &mut World, entity: EntityId) -> Result<(), LockError> {
    let (lockable, locked) = world
        .borrow::<(Option<View<Lockable>>, Option<View<Locked>>)>()
        .map_err(|_| LockError::StorageBorrowConflict)?;
    if lockable
        .as_ref()
        .and_then(|view| view.get(entity).ok())
        .is_none()
    {
        return Err(LockError::NotLockable);
    }
    if locked
        .as_ref()
        .and_then(|view| view.get(entity).ok())
        .is_some()
    {
        return Err(LockError::AlreadyLocked);
    }
    drop((lockable, locked));
    world.add_component(entity, Locked);
    Ok(())
}

/// Unlocks a locked entity with `Lockable`.
pub fn unlock_object(world: &mut World, entity: EntityId) -> Result<(), LockError> {
    let (lockable, locked, keyed) = world
        .borrow::<(
            Option<View<Lockable>>,
            Option<View<Locked>>,
            Option<View<KeyedLock>>,
        )>()
        .map_err(|_| LockError::StorageBorrowConflict)?;
    if lockable
        .as_ref()
        .and_then(|view| view.get(entity).ok())
        .is_none()
    {
        return Err(LockError::NotLockable);
    }
    if locked
        .as_ref()
        .and_then(|view| view.get(entity).ok())
        .is_none()
    {
        return Err(LockError::NotLocked);
    }
    if keyed
        .as_ref()
        .and_then(|view| view.get(entity).ok())
        .is_some()
    {
        return Err(LockError::KeyRequired);
    }
    drop((lockable, locked, keyed));
    world.delete_component::<(Locked,)>(entity);
    Ok(())
}

/// Unlocks a keyed entity when the supplied key has the required identity.
pub fn unlock_with_key(
    world: &mut World,
    entity: EntityId,
    key_entity: EntityId,
) -> Result<(), LockError> {
    let (lockable, locked, keyed, keys) = world
        .borrow::<(
            Option<View<Lockable>>,
            Option<View<Locked>>,
            Option<View<KeyedLock>>,
            Option<View<Key>>,
        )>()
        .map_err(|_| LockError::StorageBorrowConflict)?;
    if lockable
        .as_ref()
        .and_then(|view| view.get(entity).ok())
        .is_none()
    {
        return Err(LockError::NotLockable);
    }
    if locked
        .as_ref()
        .and_then(|view| view.get(entity).ok())
        .is_none()
    {
        return Err(LockError::NotLocked);
    }
    let Some(key_id) = keyed
        .as_ref()
        .and_then(|view| view.get(entity).ok())
        .map(|lock| lock.key_id)
    else {
        return Err(LockError::NotKeyed);
    };
    let Some(key) = keys.as_ref().and_then(|view| view.get(key_entity).ok()) else {
        return Err(LockError::NotAKey);
    };
    if key.id != key_id {
        return Err(LockError::WrongKey);
    }

    drop((lockable, locked, keyed, keys));
    world.delete_component::<(Locked,)>(entity);
    Ok(())
}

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
    /// The item-provided slot ownership or hand count is inconsistent.
    SlotExpansionStateInvalid,
    /// The slot is empty.
    SlotEmpty,
    /// The slot is bolted and its contents cannot be removed.
    SlotBolted,
    /// The slot owner is locked and this slot is not available while locked.
    OwnerLocked,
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
        granted_by: None,
    }))
}

/// Places a carryable item into an empty slot, enforcing equipment eligibility.
/// Equipping an item activates or creates its provided slots for the wearer.
pub fn put_item_in_slot(
    world: &mut World,
    slot_entity: EntityId,
    item_entity: EntityId,
) -> Result<(), SlotError> {
    let (
        owner,
        kind,
        existing_direct_slots,
        existing_slots,
        new_slot_kinds,
        hand_grant_count,
        total_hand_slots,
        has_hand_slots,
        provider_hand_slots,
        has_provider_hand_slots,
    ) = {
        let (entities, slots, carryable, wearable, expansions, hands, locked, available) = world
            .borrow::<(
                EntitiesView,
                Option<ViewMut<Slot>>,
                Option<View<Carryable>>,
                Option<View<Wearable>>,
                Option<View<SlotExpansion>>,
                Option<View<HandSlots>>,
                Option<View<Locked>>,
                Option<View<AvailableWhileLocked>>,
            )>()
            .map_err(|_| SlotError::StorageBorrowConflict)?;
        let Some(slots) = slots else {
            return Err(SlotError::SlotNotFound);
        };

        if carryable
            .as_ref()
            .and_then(|view| view.get(item_entity).ok())
            .is_none()
        {
            return Err(SlotError::ItemNotCarryable);
        }

        let (kind, owner, granted_by, occupied) = {
            let slot = (&slots)
                .get(slot_entity)
                .map_err(|_| SlotError::SlotNotFound)?;
            (slot.kind, slot.owner, slot.granted_by, slot.item.is_some())
        };
        if !entities.is_alive(owner) {
            return Err(SlotError::SlotExpansionStateInvalid);
        }
        let owner_locked = locked
            .as_ref()
            .and_then(|view| view.get(owner).ok())
            .is_some();
        let provider_locked = granted_by.is_some_and(|provider| {
            locked
                .as_ref()
                .and_then(|view| view.get(provider).ok())
                .is_some()
        });
        if (owner_locked || provider_locked)
            && available
                .as_ref()
                .and_then(|view| view.get(slot_entity).ok())
                .is_none()
        {
            return Err(SlotError::OwnerLocked);
        }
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

        let existing_direct_slots = if kind == SlotKind::Equipment {
            slots
                .iter()
                .with_id()
                .filter(|(_, slot)| slot.granted_by == Some(item_entity))
                .map(|(id, slot)| (id, slot.owner, slot.kind))
                .collect::<Vec<_>>()
        } else {
            Vec::new()
        };
        if existing_direct_slots
            .iter()
            .any(|(_, existing_owner, _)| *existing_owner != item_entity)
        {
            return Err(SlotError::SlotExpansionStateInvalid);
        }
        let existing_slots = if existing_direct_slots.is_empty() {
            Vec::new()
        } else {
            let mut provided_slots = Vec::new();
            collect_provided_slots(
                &slots,
                item_entity,
                item_entity,
                &mut HashSet::new(),
                &mut provided_slots,
            );
            provided_slots
        };

        let new_slot_kinds = if kind == SlotKind::Equipment && existing_direct_slots.is_empty() {
            expansions
                .as_ref()
                .and_then(|view| view.get(item_entity).ok())
                .map(|expansion| expansion.slot_kinds().to_vec())
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        let hand_grant_count = if existing_direct_slots.is_empty() {
            new_slot_kinds
                .iter()
                .filter(|kind| **kind == SlotKind::Hand)
                .count()
        } else {
            existing_slots
                .iter()
                .filter(|(_, kind)| *kind == SlotKind::Hand)
                .count()
        };
        let active_hand_slots = slots
            .iter()
            .filter(|slot| slot.owner == owner && slot.kind == SlotKind::Hand)
            .count();
        let total_hand_slots = active_hand_slots + hand_grant_count;
        if total_hand_slots > usize::from(u8::MAX) {
            return Err(SlotError::HandSlotCapacityReached);
        }
        let has_hand_slots = hands
            .as_ref()
            .and_then(|view| view.get(owner).ok())
            .is_some();
        let provider_hand_slots = slots
            .iter()
            .filter(|slot| slot.owner == item_entity && slot.kind == SlotKind::Hand)
            .count();
        let moved_provider_hand_slots = if existing_direct_slots.is_empty() {
            0
        } else {
            hand_grant_count
        };
        if provider_hand_slots < moved_provider_hand_slots {
            return Err(SlotError::SlotExpansionStateInvalid);
        }
        let provider_hand_slots = provider_hand_slots - moved_provider_hand_slots;
        let has_provider_hand_slots = hands
            .as_ref()
            .and_then(|view| view.get(item_entity).ok())
            .is_some();

        (
            owner,
            kind,
            existing_direct_slots,
            existing_slots,
            new_slot_kinds,
            hand_grant_count,
            total_hand_slots,
            has_hand_slots,
            provider_hand_slots,
            has_provider_hand_slots,
        )
    };

    if kind == SlotKind::Equipment {
        if existing_direct_slots.is_empty() {
            for kind in new_slot_kinds {
                world.add_entity(Slot {
                    owner,
                    kind,
                    item: None,
                    granted_by: Some(item_entity),
                });
            }
        } else {
            let mut slots = world
                .borrow::<ViewMut<Slot>>()
                .map_err(|_| SlotError::StorageBorrowConflict)?;
            for (slot_entity, _) in existing_slots {
                let mut slot = (&mut slots)
                    .get(slot_entity)
                    .map_err(|_| SlotError::SlotExpansionStateInvalid)?;
                slot.owner = owner;
            }
        }
        if hand_grant_count > 0 {
            if has_provider_hand_slots {
                let mut hands = world
                    .borrow::<ViewMut<HandSlots>>()
                    .map_err(|_| SlotError::StorageBorrowConflict)?;
                let mut hands = (&mut hands)
                    .get(item_entity)
                    .map_err(|_| SlotError::SlotExpansionStateInvalid)?;
                hands.slot_count = u8::try_from(provider_hand_slots)
                    .map_err(|_| SlotError::SlotExpansionStateInvalid)?;
            } else if provider_hand_slots > 0 {
                world.add_component(
                    item_entity,
                    HandSlots {
                        slot_count: u8::try_from(provider_hand_slots)
                            .map_err(|_| SlotError::SlotExpansionStateInvalid)?,
                    },
                );
            }
        }
    }

    if hand_grant_count > 0 {
        if has_hand_slots {
            let mut hands = world
                .borrow::<ViewMut<HandSlots>>()
                .map_err(|_| SlotError::StorageBorrowConflict)?;
            let mut hands = (&mut hands)
                .get(owner)
                .map_err(|_| SlotError::SlotExpansionStateInvalid)?;
            hands.slot_count =
                u8::try_from(total_hand_slots).map_err(|_| SlotError::HandSlotCapacityReached)?;
        } else {
            world.add_component(
                owner,
                HandSlots {
                    slot_count: u8::try_from(total_hand_slots)
                        .map_err(|_| SlotError::HandSlotCapacityReached)?,
                },
            );
        }
    }

    let mut slots = world
        .borrow::<ViewMut<Slot>>()
        .map_err(|_| SlotError::StorageBorrowConflict)?;
    let mut slot = (&mut slots)
        .get(slot_entity)
        .map_err(|_| SlotError::SlotNotFound)?;
    slot.item = Some(item_entity);
    Ok(())
}

/// Removes and returns the item in a slot.
///
/// Slots provided by equipped items move back inside their provider and retain
/// their contents when the provider is removed.
pub fn take_item_from_slot(
    world: &mut World,
    slot_entity: EntityId,
) -> Result<EntityId, SlotError> {
    let (item, owner, owner_hand_slots, provider_hand_slots, has_provider_hand_slots) = {
        let (entities, slots, bolted_slots, hands, locked, available) = world
            .borrow::<(
                EntitiesView,
                Option<ViewMut<Slot>>,
                Option<View<BoltedSlot>>,
                Option<ViewMut<HandSlots>>,
                Option<View<Locked>>,
                Option<View<AvailableWhileLocked>>,
            )>()
            .map_err(|_| SlotError::StorageBorrowConflict)?;
        let Some(mut slots) = slots else {
            return Err(SlotError::SlotNotFound);
        };
        let (kind, owner, granted_by, item) = {
            let slot = (&slots)
                .get(slot_entity)
                .map_err(|_| SlotError::SlotNotFound)?;
            (slot.kind, slot.owner, slot.granted_by, slot.item)
        };
        let item = item.ok_or(SlotError::SlotEmpty)?;
        if !entities.is_alive(owner) || !entities.is_alive(item) {
            return Err(SlotError::SlotExpansionStateInvalid);
        }
        let owner_locked = locked
            .as_ref()
            .and_then(|view| view.get(owner).ok())
            .is_some();
        let provider_locked = granted_by.is_some_and(|provider| {
            locked
                .as_ref()
                .and_then(|view| view.get(provider).ok())
                .is_some()
        });
        if (owner_locked || provider_locked)
            && available
                .as_ref()
                .and_then(|view| view.get(slot_entity).ok())
                .is_none()
        {
            return Err(SlotError::OwnerLocked);
        }
        if bolted_slots
            .as_ref()
            .and_then(|view| view.get(slot_entity).ok())
            .is_some()
        {
            return Err(SlotError::SlotBolted);
        }
        let provided_slots = if kind == SlotKind::Equipment {
            let mut provided_slots = Vec::new();
            collect_provided_slots(
                &slots,
                item,
                owner,
                &mut HashSet::new(),
                &mut provided_slots,
            );
            provided_slots
        } else {
            Vec::new()
        };
        let released_hand_slots = provided_slots
            .iter()
            .filter(|(_, kind)| *kind == SlotKind::Hand)
            .count();
        let (owner_hand_slots, provider_hand_slots, has_provider_hand_slots) =
            if released_hand_slots > 0 {
                let Some(hand_slots) = hands.as_ref().and_then(|view| view.get(owner).ok()) else {
                    return Err(SlotError::SlotExpansionStateInvalid);
                };
                if usize::from(hand_slots.slot_count) < released_hand_slots {
                    return Err(SlotError::SlotExpansionStateInvalid);
                }
                let provider_hand_slots = slots
                    .iter()
                    .filter(|slot| slot.owner == item && slot.kind == SlotKind::Hand)
                    .count();
                let total_provider_hand_slots = provider_hand_slots + released_hand_slots;
                if total_provider_hand_slots > usize::from(u8::MAX) {
                    return Err(SlotError::HandSlotCapacityReached);
                }
                (
                    Some(usize::from(hand_slots.slot_count) - released_hand_slots),
                    Some(total_provider_hand_slots),
                    hands
                        .as_ref()
                        .and_then(|view| view.get(item).ok())
                        .is_some(),
                )
            } else {
                (None, None, false)
            };

        for (provided_slot_entity, _) in provided_slots {
            let mut provided_slot = (&mut slots)
                .get(provided_slot_entity)
                .map_err(|_| SlotError::SlotExpansionStateInvalid)?;
            provided_slot.owner = item;
        }
        let mut slot = (&mut slots)
            .get(slot_entity)
            .map_err(|_| SlotError::SlotNotFound)?;
        slot.item = None;
        (
            item,
            owner,
            owner_hand_slots,
            provider_hand_slots,
            has_provider_hand_slots,
        )
    };

    if let (Some(owner_hand_slots), Some(provider_hand_slots)) =
        (owner_hand_slots, provider_hand_slots)
    {
        let add_provider_hand_slots = {
            let Some(mut hands) = world
                .borrow::<Option<ViewMut<HandSlots>>>()
                .map_err(|_| SlotError::StorageBorrowConflict)?
            else {
                return Err(SlotError::SlotExpansionStateInvalid);
            };
            {
                let mut owner_hands = (&mut hands)
                    .get(owner)
                    .map_err(|_| SlotError::SlotExpansionStateInvalid)?;
                owner_hands.slot_count = u8::try_from(owner_hand_slots)
                    .map_err(|_| SlotError::SlotExpansionStateInvalid)?;
            }
            if has_provider_hand_slots {
                let mut provider_hands = (&mut hands)
                    .get(item)
                    .map_err(|_| SlotError::SlotExpansionStateInvalid)?;
                provider_hands.slot_count = u8::try_from(provider_hand_slots)
                    .map_err(|_| SlotError::SlotExpansionStateInvalid)?;
                false
            } else {
                true
            }
        };
        if add_provider_hand_slots {
            world.add_component(
                item,
                HandSlots {
                    slot_count: u8::try_from(provider_hand_slots)
                        .map_err(|_| SlotError::SlotExpansionStateInvalid)?,
                },
            );
        }
    }

    Ok(item)
}

/// Stores the number of hand slots owned by an entity, from 0 to 255.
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
