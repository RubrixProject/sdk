# Design of the SDK

Decisions behind it: D-0004, D-0008, D-0027, D-0029. **Built:** multiplayer marks, prediction and messages (Phase 4), tables, inputs, commands, random numbers, log, reload (Phase 1), visible rows (Phase 2), bodies, characters, cameras, words, questions (Phase 3). Everything under "Planned" is not.

Exact functions are in the documentation of the code: `cargo doc -p sdk --no-deps`. Complete games are in `samples/`, from short to long: `counter`, `village`, `arena`.

## A small game

```rust
use sdk::prelude::*;

#[table(replicated, saved)]
struct Coin {
    #[field(position)]
    pos: Vec3,
    #[field(look, default = Asset::CYLINDER)]
    look: Asset,
    value: u32,
}

#[game]
struct Arena {
    coins: Table<Coin>,
}

impl Game for Arena {
    fn start(&mut self, world: &mut World) { /* fill tables */ }
    fn tick(&mut self, world: &mut World) { /* read inputs, change tables, send commands */ }
}
```

The marks say what the engine does with a table: `replicated` rows go to players near them (Phase 4), `saved` ones into saves. A row with a `position` and a `look` is shown.

## Tables

- A table is a set of columns, one per field, with a stable id per row and cheap deletion.
- One declaration serves network, saves, inspector, hot reload and debugging. That is the main reason tables exist.
- Access by row is convenient (`get`, `get_mut`, `iter`), access by column is fast (`columns_mut`). `split` gives the columns and a way to find rows at the same time.
- Simple loops over a column of numbers vectorise. Loops over `Vec3` do not on WebAssembly: that is most of the 15 percent that `arena` loses against native code.
- Bullets that nobody else needs to see, sparks and temporary data do not belong into tables. Plain vectors are fine, marked `#[scratch]`.

**Permanent numbers** come from names: the SDK hashes the first name of a table or field at compile time. Nothing to write or to keep in a file. A renamed one keeps its number with `was`:

```rust
#[field(was = "gold")]
coins: u64,
```

Forgetting `was` looks like a removed and a new field. The engine reports both when it loads the new code. Two names with the same number are an error while compiling.

## Rows that players see

Nothing is sent to be drawn. The author marks fields, and the engine shows the rows as they are after each tick: `position`, `look`, `rotation`, `scale`, `colour`, `jump`. The documentation of `Row` explains each one, and `contracts/docs/game-interface.md` says exactly what the engine makes of them.

- **Something is visible at once.** A marked field without a default starts as a white block of one metre, not as nothing.
- **Movement needs no work.** The engine shows places between two ticks. A row that is somewhere else at once, for example after a portal, changes its `jump` number. It is a number and not a yes or no, because somebody would have to take the yes back.
- **Wrong types are errors at the field,** with words: "`Vec2` is not a position".
- `Asset` names the models that every engine has, such as `Asset::FIGURE`. Models made by authors come with projects in Phase 5. `Asset::own(1)` is a number of the game itself, today only useful for sounds and effects.
- Models look along `-z`. `angle_towards` and `direction_at` translate between a direction and the angle of a `rotation`, so nobody needs to know that.

## Bodies, cameras and words

The same idea carries on: a field marked `body` gives a row a body, `follow` makes it a camera, `words` a line of text on the screen. There is nothing to create, to remove or to keep in step. The documentation of `Row` lists all marks.

- **The engine writes into the fields of the game:** place, rotation, speed, whether a character stands. It does so before the tick, so the code of a tick always sees one state. Writing another value back moves the body.
- **A character needs two lines:** `person.walk = input.walk() * 5.0`, and `person.speed.y = 5.0` to jump. Stairs, slopes and moving floors are the work of the engine.
- **Questions have no return value.** `world.cast(...)` asks what is in the way, and `world.hits()` has the answer in the next tick. That is a little inconvenient and keeps the rule that a tick depends only on its inbox. The question carries a number, so several answers can be told apart.
- **Zones** (`Body::ZONE`) notice what enters and leaves them: coins, goals, traps. What a row touches is in `world.touches()`, if it has a field marked `touch`.
- Players turn the camera themselves. The game reads where they look with `input.angle()` and `input.look()`.

## Players

`world.players()` lists everybody in the game with what they are doing. `input.holds(Button::RUN)`, `input.presses(Button::JUMP)` for the tick in which it goes down, `input.walk()` for a direction in the world. Nobody sees keys, so gamepads work in every game.

`#[game(ticks = 60)]` chooses how often `tick` runs: 60, 30 or 20 times per second, 30 without the option. A key has its effect in a picture after 17 ms with 60 ticks and after 22 ms with 30, half of the time (measured). So 60 is for games of skill, like `playground`. With 30, a game has twice as much time for each tick, and bodies move as evenly, because physics always makes 60 steps.

## Changed code

The engine moves rows, ids and fields to the new version. The table of all cases is in `contracts/docs/game-interface.md`.

- `#[field(default = 100.0)]` fills new fields. Otherwise they are zero.
- `migrate` runs instead of `start` and can read every old table and field, including removed ones.
- **Everything else starts fresh.** A field of the game that is not a table must be marked `#[scratch]`, so nobody loses state by surprise. Rebuild it in `tick` or `migrate`.

`samples/village` and its second version in `examples/` show all of this.

## Rows and their identity

A row id contains a generation, so an old id never points to a new row. `Id<Unit>` cannot be used for another table.

## World

`World` is the only door to the engine: inputs of players, time, random numbers, commands. Commands are collected and handed over at the end of the tick. Nothing in it waits or calls the engine.

Time and random numbers come only from here. Therefore the same inputs give the same game, which makes replays, tests and prediction possible.

## Mistakes

- A panic ends the tick, and the game continues from its last checkpoint. The message names file and line.
- `log!` and `warn!` write lines for the author. There is a limit per tick.
- Authors never write `unsafe`. Inside the SDK it exists only in `glue.rs`, for the functions the engine calls.

## Size

| | Module | Machine code |
|---|---|---|
| `counter` | 39,768 bytes | 122 KB (Phase 3) |
| `arena` | 101,819 bytes | 280 KB (Phase 3) |

Before Phase 1 we expected a few kilobytes for `counter`. Its own code is that small, but every module also carries the parts of Rust's standard library that manage memory and format panic messages (about 25 KB, paid once), and function names for error reports (8 KB).

## Multiplayer

Mark public tables `#[table(replicated)]`. Add `important` for characters, `near` for a 32 m radius or `owner` for private cameras and HUD rows with a `#[field(player)]` number. Unmarked tables stay on the authority. Maintain stable ids. Use `world.players()` on the server to create or remove a character with player, body, position, ground, velocity and walk roles.

The same tick predicts movement unless you supply `Game::predict`. Only nearby replicated tables and local input are available. Use `world.local_player()` to find your player. Games without a controller can also receive events and issue requests here. Share your movement routine there when the full tick needs private data. Never award anything in prediction. See `samples/playground`. Button 2 requests a colour change online.

For explicit actions, declare `world.accept(1, 0, 2)` every server tick (type 1, zero bytes, twice a second). Send `world.request(1, &[])` on a button edge in prediction. Read `world.messages()` on the server, check the player's rights and the payload, then respond with `world.event(player, 1, &[])`. Events arrive in `world.messages()` in prediction. Movement needs none of these calls.

## Trying authored levels

The default game for a Studio project is `samples/explorer`. The engine supplies static collisions and visuals. The game reads the start point from `world.argument()` as three comma-separated coordinates, owns the moving characters and their cameras, and shares its movement code with prediction. Press 1 to return. A project can select any matching project-relative Wasm module and its own single-line start argument instead. The SDK has no dependency on authoring or graphics.

## Planned

- **Keys for saved rows,** such as a player number, chosen by the game.
- **Larger games** may use `bevy_ecs` inside the module and copy what the engine needs into tables. This costs about 30 percent more tick time and a module nine times as large (measured in a small game).
- **Several cores:** worker functions with copied inputs.
- **Standalone programs (Phase 7).** The same source already compiles as a normal native program: `sdk::native`, used by tests. The program around it, with engine and window, will live in `engine`, so the SDK still does not depend on it.

## What good looks like

- A newcomer changes a sample and sees the result within 3 s of saving. Now: 1.4 s.
- A mistake in a game gives a message with file and line, not a frozen program.
- `arena` stays under 100 KB as a module.
