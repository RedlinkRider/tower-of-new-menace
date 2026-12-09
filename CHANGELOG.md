# Changelog

## Unreleased

### Fixed bugs

- Import Shipyard's iteration trait so slot operations compile.
- Release slot views before adding a missing hand-slot component when removing equipment.

### Features

- Open and render an empty game window when the project runs.

### Architecture

- Define the player as a Shipyard entity with documented control, position, and movement-speed components.
- Add inventory and hand slot entities, with carryable items as the slot eligibility marker.
- Bound hand-slot capacity with a `u8`-backed `HandSlots` component.
- Add equipment slots for wear-capable entities and a `Wearable` item marker.
- Enforce slot ownership, hand capacity, carryability, and wearable eligibility in slot operations.
- Prevent removal of contents from bolted slots, including equipment slots.
- Let equipped items grant typed slots to their wearer and retain their contents when unequipped.
- Add lockable object state and per-slot access while locked.
- Add reusable matching keys and keyed locks.
- Add documented open-state components and record the planned lock/open incompatibility without enforcing it.
- Add an `Interactable` marker for entities that can be targeted by interaction actions.
- Record future component concepts implied by slot access, interactions, movement, and key availability.
