# Brainstorm

## component ideas

Player
* Control
* Camera
* Health
* Inventory
* Interact
* Equip

Gun
* Shoots Projectile

Door
* Openable
* Lockable

General Entity
* Faction
* Hostile To Faction
* Bolted/Moving
* Capable Of Eating
* Poisonous
* Venomous

General Object
* Hackable
* Flammable
* Conductive
    * Charged
* Interactable
* Edible
* Sharp
* Container


## tidbits

Project structure idea:

Module	Responsibility
game	Game loop, state, initialization
simulation	ECS components, systems and interactions
generation	Procedural towers, puzzles, creatures and items
world	Geography, spatial representation, locations
presentation	Rendering, input, UI, audio
data/	Authored definitions, templates and generation rules
assets/	Graphics, sounds, fonts

---

Lore: New Menace is a colonized planet, Weird West esque location

---

Let's have the usual abstracto