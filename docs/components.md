# Component catalog

This catalog summarizes component concepts. Rust component types and their API documentation live in [`src/simulation/components.rs`](../src/simulation/components.rs); keep entity compositions broad in [entities](entities.md).

## `PlayerControlled`

- **Purpose:** Marks the entity that receives the user's control input.
- **Data:** None in the current single-player concept; whether control needs an owner identifier is open.
- **Writers:** Game setup or a control-assignment system attaches or removes the marker.
- **Readers:** Input translation selects the marked entity and produces its movement intent.
- **Invariant:** The intended single-player setup has one marked entity at a time.

## `Interactable`

- **Purpose:** Marks an entity that can be targeted by interaction actions.
- **Data:** None; action-specific behavior and requirements belong to interaction systems.
- **Writers:** Entity setup or gameplay effects that enable or disable interaction.
- **Readers:** Future interaction systems that select eligible targets.
- **Invariant:** This marker alone does not define interaction range, available actions, or whether an action succeeds.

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

## `Inventory`

- **Purpose:** Marks an entity that can own inventory slots.
- **Data:** None; the number of inventory slots is represented by separate slot entities.
- **Writers:** Entity setup adds the component; inventory operations create and remove owned slots.
- **Readers:** Inventory operations select slots owned by this entity.
- **Invariant:** An inventory may own any number of slots.

## `Slot`

- **Purpose:** Represents one place that can hold an item. Create it with `create_slot`; transfer contents with `put_item_in_slot` and `take_item_from_slot`.
- **Data:** Current owner entity, slot kind, optional item entity, and optional slot-providing item.
- **Writers:** Slot creation and item transfer systems.
- **Readers:** Inventory, hand, and equipment systems.
- **Invariant:** An occupied slot refers to a `Carryable` entity, and an item can occupy at most one slot. Equipment slots additionally require `Wearable`; contents of bolted slots cannot be removed. Slots owned by a locked entity or provided by a locked item are inaccessible unless they have `AvailableWhileLocked`. Provided slots and their contents move inside their provider when it is unequipped.

Each slot is a separate Shipyard entity with one `Slot` component. `SlotKind` distinguishes inventory, hand, and equipment slots. `create_slot` checks the owner's capability and enforces the `HandSlots` count. Slots provided by equipped items change owner to the wearer while equipped and return to the item when it is unequipped, carrying their contents with them.

## `Lockable`

- **Purpose:** Marks an entity that supports explicit lock and unlock operations.
- **Data:** None; the current state is represented by `Locked`.
- **Writers:** `lock_object`, `unlock_object`, and `unlock_with_key` add or remove `Locked`.
- **Readers:** Slot access checks and future open/close operations.
- **Invariant:** Only entities with this component may be changed by the lock and unlock operations.

## `Key`

- **Purpose:** Gives an item an identity that keyed locks can accept.
- **Composition:** Attach this capability to a normal world entity alongside other components such as `Carryable`.
- **Data:** A `KeyId` shared with compatible locks.
- **Writers:** Authored item setup defines the identity.
- **Readers:** `unlock_with_key` compares the supplied key with the lock.
- **Invariant:** Keys are reusable; unlocking does not consume them. Add `Carryable` separately if the key should fit into slots.

## `KeyedLock`

- **Purpose:** Requires a matching key to unlock a `Lockable` entity.
- **Data:** Required `KeyId`.
- **Writers:** Authored object setup defines the identity.
- **Readers:** `unlock_object` refuses the lock; `unlock_with_key` checks the supplied key.
- **Invariant:** Only a `Key` with the same `KeyId` can unlock it.

`KeyId` is a small shared identity value, not a component. Reusing an ID makes one key fit multiple locks.

## `Locked`

- **Purpose:** Marks an entity that is currently locked.
- **Data:** None.
- **Writers:** `lock_object` adds it; `unlock_object` removes it.
- **Readers:** Slot access checks and future open/close operations.
- **Invariant:** Slots owned by this entity or provided by this entity are inaccessible unless marked `AvailableWhileLocked`.

## `Openable`

- **Purpose:** Marks an entity that can have open and closed states.
- **Data:** None; the current state is represented by `Open` being present or absent.
- **Writers:** Entity setup and future open/close behavior.
- **Readers:** Future interaction and presentation systems.
- **Invariant:** This marker describes a capability; it does not currently enforce state transitions.

## `Open`

- **Purpose:** Marks an `Openable` entity that is currently open.
- **Data:** None.
- **Writers:** Entity setup and future open/close behavior.
- **Readers:** Future interaction and presentation systems.
- **Invariant:** This marker records state only; it does not currently prevent adding `Locked`.

## Planned composition constraints

This planned interaction constraint is documented for reference and is not currently enforced by component operations:

- `Locked` and `Open` should not coexist. Locking an open entity and opening a locked entity should be rejected.

Locked inventory access is already handled by slot access checks; `AvailableWhileLocked` exempts selected slots.

## `AvailableWhileLocked`

- **Purpose:** Keeps a slot accessible while its owner is locked.
- **Data:** None; attach it to the entity that has `Slot`.
- **Writers:** Entity setup or gameplay effects that configure access.
- **Readers:** `put_item_in_slot` and `take_item_from_slot`.
- **Invariant:** This marker exempts only that slot from its owner's or provider's locked state; bolting still prevents removal.

## `BoltedSlot`

- **Purpose:** Locks the contents of a slot in place.
- **Data:** None; attach it to the entity that has `Slot`.
- **Writers:** Entity setup or gameplay effects that bolt or unbolt a slot.
- **Readers:** `take_item_from_slot` rejects a bolted slot.
- **Invariant:** Bolting blocks removal regardless of slot kind, including equipment slots.

## `Carryable`

- **Purpose:** Marks an item that can be picked up and stored in a slot.
- **Data:** None.
- **Writers:** Entity setup or gameplay effects that change whether the item can be carried.
- **Readers:** Pickup and item-transfer systems.
- **Invariant:** Only entities with this component may occupy a slot.

## `HandSlots`

- **Purpose:** Declares how many hand slots an entity owns.
- **Data:** A `u8` slot count, allowing 0 through 255 hand slots.
- **Writers:** Entity setup and gameplay effects that change hand capacity.
- **Readers:** Hand-slot setup and item-transfer systems.
- **Invariant:** The owner has exactly `slot_count` `SlotKind::Hand` slot entities, including slots provided by equipped items.

## `EquipmentSlots`

- **Purpose:** Marks an entity that can own slots for worn or equipped items.
- **Data:** None; individual slots are separate entities.
- **Writers:** Entity setup adds the component; equipment setup creates owned equipment slots.
- **Readers:** Equipment and item-transfer systems.
- **Invariant:** Only owners with this component may own `SlotKind::Equipment` slots.

## `Wearable`

- **Purpose:** Marks a carryable item that can be worn or equipped.
- **Data:** None.
- **Writers:** Entity setup or gameplay effects that change whether the item can be worn.
- **Readers:** Equipment transfer systems.
- **Invariant:** An equipment slot may contain only an entity with both `Carryable` and `Wearable`.

## `SlotExpansion`

- **Purpose:** Declares the slot kinds an equipped item adds to its wearer.
- **Data:** A list of `SlotKind` values, one for each provided slot.
- **Writers:** Authored item setup defines the list.
- **Readers:** Equipment transfer operations create, activate, and deactivate the provided slots.
- **Invariant:** Provided slots are active on the wearer while equipped and nested inside the item while unequipped. Their contents remain in place across both states.
