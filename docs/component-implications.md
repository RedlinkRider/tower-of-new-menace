# Implied future components

This note records component concepts suggested by the current composition model and its planned interactions. These are design candidates, not implemented components or approved API decisions. The current component inventory is in [the component catalog](components.md); broader loose ideas remain in [the brainstorm](brainstorm.md).

## Direct implications

### Slot access by object state

`Locked` already changes access to an entity's `Slot`s, with `AvailableWhileLocked` as a per-slot exception. The planned `Open` state raises the same question for openable containers: should closed containers hide some or all of their slots? A future per-slot capability such as `AvailableWhileClosed` could express exceptions, or a more general access policy could cover multiple states. This needs a design choice before implementation.

### Interaction reach

`Interactable` now marks valid targets for interaction actions. A future range or reach rule could determine whether an actor can use them. That may belong to a system or action data rather than a separate component.

### Passage and movement blocking

An openable door implies a possible connection between `Open` and movement through the world. A future passage or movement-blocking capability could make a closed door obstruct traversal and an open one allow it. The game has not yet established its collision or map representation, so the component shape is undecided.

### Key availability

`Key` identifies what can unlock a `KeyedLock`, while `Carryable` only makes the key eligible for slots. The current unlock operation accepts a key entity directly; it does not require that the actor carries or can reach it. A future interaction rule may resolve usable keys through inventory, hands, or nearby entities. That may be a system rule rather than another component.

## Related concepts already present

- `Wearable` plus `SlotExpansion` covers equipment that grants slots while equipped; slot containment represents whether it is equipped.
- `BoltedSlot` covers equipment that cannot be removed from its slot. That naturally keeps any slots it provides active.
- `Inventory` and `Slot` already represent containment. A distinct `Container` component would only be useful if containers need behavior beyond owning slots, such as open-state access or interaction targeting.

## Scope note

Ideas such as health, factions, hostility, fire, poison, and projectile behavior are present in the brainstorm, but they do not follow directly from the current inventory, equipment, and lock interactions. They remain broader gameplay concepts rather than implications of this component model.
