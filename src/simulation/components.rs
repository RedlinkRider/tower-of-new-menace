use glam::Vec2;
use shipyard::{EntityId, World};

/// Marks the entity that receives the user's control input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlayerControlled;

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
