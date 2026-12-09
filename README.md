# xmip-core-action

What an operator can do to an object, wherever it is found (ADR-0052,
amendment 2026-12-09; the owner, 2026-12-09: *An Action can be done to an
item that can be handled, regardless how it is found*). It holds no I/O and
depends on nothing: what a type declares is static data, and every crate
that finds, publishes or takes an object depends on this one.

## The surface

- **An action belongs to the type of an object; the type implements the
  trait that declares its actions.** An `ObjectType` declares its `Action`s
  once, as static data, and a type of object implements `Actionable`, the
  trait named for what it gives: that an object of the type can be acted
  on. A Report or a view only finds objects and owns no action. The records
  a node publishes implement it where they are declared, in
  `xmip-core-observe` (a Message with no Journey, a failed Message by its
  Journey, a Subscription, an Event subscription); the objects a Report
  finds that no node publishes are here: `SendPortObject`,
  `ReceiveLocationObject`, `SettingObject`, `IdentityObject` and
  `CrossingObject`.
- **The types and their actions**, `TYPES`: a Message, Replay where it has
  no Journey; a Journey, Resume and Dismiss where it failed; a
  Subscription, Pause and Resume; an Event subscription, Pause, Resume and
  Remove; what takes work, `HELD` — a node, a stage, a Receive Location, a
  Work Process and a Send Port — Pause and Resume, each taken by the node
  that runs it at its door, which holds it until it is resumed (ADR-0014,
  amendment 2026-12-09); a setting, Configure; an Identity, Export and Erase, not yet
  available; a Firewall crossing, Open and Close, outside. A Stream has no
  action, and an Instance none of its own. A module's own types number
  from `MODULE_TYPES`, 0x8000.
- **An action is named by `ActionId`**, its type's number and its own in
  one `u32` across the C ABI (`xmip_operate.h` section 30), never by a
  name, and **its kind is closed**, `ActionKind`: an act, taken at the node
  that owns the object; a configure, a change to `cluster.xmip`; an
  outside, done by whoever owns it; or not yet available. A Report's
  finding names its actions in these kinds (`xmip-core-report`).
- **`preview`** says before a confirmation, per object, whether the action
  applies and why not, and the one sentence a confirmation asks: the words
  every surface greys an action in.
- **`Order`** is one action asked of one node on one object, with the state
  its asker found the object in, and **`Act`** names pause, resume, remove,
  replay and dismiss once. An act reaches its node through a door and Xmip
  Storage (ADR-0014, amendment 2026-11-13; `xmip-core-runtime`'s act
  watch), and a snapshot is never acted on.

## Where it came from

`xmip-core-observe`'s `action` and `order` until 2026-12-09, moved here
whole the same day (the owner: *Prefer repos, modules instead of baking
things into an existing module or repo where functionality, enums or
objects does not belong*): acting is no observation. Every crate that read
them through `observe` reads them here, with no re-export left behind.

## Build and test

```sh
cargo test -p xmip-core-action
```
