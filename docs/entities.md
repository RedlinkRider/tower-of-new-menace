# Entities

### Player

A player character is a world entity whose composition may include user control, a 2D position, movement, and other capabilities as the design requires. Component definitions and their Rust documentation live under `src/simulation/components`; this document keeps entity descriptions broad.

For movement, the input layer maps WASD to a 2D movement intent for the user-controlled entity. A simulation system applies that intent to its position; input handling does not move the entity directly. The renderer reads the resulting position to display it.

Camera behavior belongs to presentation and need not be a player component.
