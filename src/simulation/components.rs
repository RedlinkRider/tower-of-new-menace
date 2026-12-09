use glam::Vec2;
use shipyard::{EntityId, World};

/// Marks the entity that receives the user's control input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlayerControlled;

/// Marks an entity that can own any number of inventory slots.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Inventory;

/// Marks an entity that can own equipment slots for worn items.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Slot {
    /// Entity that owns this slot.
    pub owner: EntityId,
    /// How this slot is used.
    pub kind: SlotKind,
    /// Item currently occupying the slot, if any.
    pub item: Option<EntityId>,
}

/// Marks an entity whose item can be picked up and stored in a slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Carryable;

/// Marks a carryable item that can be placed in an equipment slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Wearable;

/// Stores the number of hand slots available to an entity, from 0 to 255.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HandSlots {
    /// Number of hand slots owned by this entity.
    pub slot_count: u8,
}

/// Stores a continuous position in 2D world coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Position2D(pub Vec2);

/// Stores movement speed in world units per second.
#[derive(Debug, Clone, Copy, PartialEq)]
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
