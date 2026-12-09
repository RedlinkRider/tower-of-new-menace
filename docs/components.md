# Component catalog

This catalog summarizes component concepts. Rust component types and their API documentation live in [`src/simulation/components.rs`](../src/simulation/components.rs); keep entity compositions broad in [entities](entities.md).

## `PlayerControlled`

- **Purpose:** Marks the entity that receives the user's control input.
- **Data:** None in the current single-player concept; whether control needs an owner identifier is open.
- **Writers:** Game setup or a control-assignment system attaches or removes the marker.
- **Readers:** Input translation selects the marked entity and produces its movement intent.
- **Invariant:** The intended single-player setup has one marked entity at a time.

## `Position2D`

- **Purpose:** Stores an entity's location in the 2D game world.
- **Data:** Two continuous coordinates represented by `glam::Vec2`.
- **Writers:** Movement and other simulation systems that change location.
- **Readers:** World interaction and presentation systems that need the entity's location.
- **Invariant:** Both coordinates use the same world coordinate space.

## `MovementSpeed`

- **Purpose:** Stores the rate used by movement to turn an intent into displacement.
- **Data:** A finite, nonnegative speed in world units per second.
- **Writers:** Entity setup and gameplay effects that change movement speed.
- **Readers:** The movement system.
