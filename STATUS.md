# Status of sdk

Update this file in the same commit as the work it describes. Keep it to one page.

## Works today

- `sdk` for game interface 0.4: tables, row ids, players and their buttons, commands, random numbers and logging, and the attributes `#[table]` and `#[game]`.
- Arena also replicates only the local camera and keeps its steering grid on the server.
- Multiplayer visibility and priority marks, an optional prediction routine and reliable requests and events. Playground has shared objects, a camera for each player and a server-checked change of colour.
- Marks make rows visible, give them bodies, and turn them into cameras or lines of text. Questions to physics (`World::cast`, `World::look_around`) with answers in the next tick, and touches.
- `samples/counter`, the smallest game, and `samples/arena`, a game with realistic load (`units=5000` as argument).
- `samples/village` shows what happens to a running game when tables change. `samples/faulty` misbehaves on request, for tests of the engine: it can also fill a table with things that cannot be shown, with walls that would keep a graphics card busy for seconds, or with a million bodies, and it can flood the engine with questions, sounds, effects and words.
- `samples/explorer` is the default playable visitor in an authored scene. The start argument is a spawn point in metres. It runs in single-player and authoritative loopback rooms without editor dependencies.
- `samples/playground` is a game with everything: bodies, a character, doors and moving floors, things to carry and throw, sounds, effects, and lines on the screen. `bodies=1000` as argument puts so many more things into its yard.
- Module sizes in release: counter 39,768 bytes, playground 157,169 bytes, arena 101,819 bytes. Arena exceeds 100,000 bytes by 1,819 bytes. Its camera cost 2 KB.

## In progress

The first Windows developer preview includes pinned standalone builds and CI. The library stays permissive and sample code uses 0BSD. Run `python prepare.py --check` from a fresh clone.


## Next

Whatever `playground` shows to be missing or awkward when people play it.

## Known problems

None.

Standalone builds preserve development line tables for game diagnostics and apply the same dependency profile to nested Cargo runs. The standalone formatter checks all local workspace members without following other repositories’ test dependencies.
