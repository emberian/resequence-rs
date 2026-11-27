# resequence

A Rust simulation of timestamped entity histories, linked temporal copies and moving observers, inspired by Achron's Resequence engine (2011).

## Features

- **Event-Linked Entities**: Entities store history as timestamped events, not full snapshots. O(log n) historical queries via binary search.
- **Timewaves**: Execution contexts that move through time at variable speeds. Multiple waves can view the same timeline at different positions.
- **Identity Linking**: When entities time-travel (chronoport), they create linked duplicates sharing a "name ID" for paradox detection.
- **Sorted Wave Processing**: Timewaves are sorted by position each tick. Adjacent waves can share cached event timestamps when their positions cross.

## What carries over from Achron?

Achron shipped developer documentation alongside the game. The paths below refer to a local game installation. The binary observations identify routines by virtual address in one Windows `Resequence.exe` (SHA-256 `54c2a9234fcb0457d1f3abb44e2965cb1606f6b3b2bc7182cd7a72d7da333ff6`). They describe static inspection of that build. Behavior during a full replay remains a separate question.

- **Identity.** The Rescript reference describes a stable 16-bit `Name` across chronoports. A unit number can change or be reused. Its `NextUnitOfSameName` cursor excludes the caller, returns zero at the end, and restarts on the next call. Changing the subject or starting the script again also resets it. Rust gives a new copy a fresh `EntityId` and the source's `NameId`. Its group query includes the caller once linked and is empty for an unlinked singleton. Its successor query follows insertion order from the supplied ID. The Windows iterator also filters candidates by the current wave's event, accepting status nibbles 2, 3 and 4 (dispatch at `0x00421f08`, predicate `0x00407810`). A count of stored Rust copies therefore answers a different question from a count of visible Rescript peers. See `doc/RescriptReference.txt`, entries `Name` and `NextUnitOfSameName`.
- **Departure and arrival.** The native port routine reads a source event through the processing context's slot, writes departure status 5 and records the destination at target plus one in a 28-bit time field. The destination's initial status nibble is zero in both inspected branches. Destination selection can reuse a matching slot, and the routine processes carried units recursively. The subsequent visible arrival depends on later processing. See routines `0x0041b340` and `0x004064f0`. In Rust, a successful call copies the latest *stored* payload, including a future-dated one, to one fresh same-name entity. Its first event has status `Prebirth` (3) at `target_tick + 1`. The [chronoport tests](tests/chronoport_fibers.rs) check this model, including a departure at an already occupied tick.
- **Travel limits.** The game release notes describe a command beyond maximum range taking effect at the furthest permitted distance. The Rust API checks optional past and future windows and returns an error for a target outside them. See `doc/ReleaseNotes.txt`, entries for “beyond max range”.
- **Waves.** The shipped guide's 3× wave runs scripts and actions at three intervening ticks before the player's next tick. The Windows scheduler orders waves by frame and breaks ties by descending target (routine `0x0040ba40`). Rust's `tick_by` advances each wave once, sorts by resulting position, visits those positions and copies newer cached event timestamps on eligible crossings. Its public wave read looks up the event at the wave's position in the timeline. See `doc/ResequenceDevelopment.html`, the 3× execution example, and [the Rust scheduler](src/lib.rs).

## Quick Start

```rust
use resequence::{Engine, EntityState};

#[derive(Clone, Default, Debug)]
struct Unit {
    hp: i32,
    x: f32,
    y: f32,
}

impl EntityState for Unit {}

fn main() {
    let mut engine = Engine::<Unit>::new();

    // Spawn a unit
    let unit = engine.spawn(Unit { hp: 100, x: 0.0, y: 0.0 });

    // Advance time
    for _ in 0..10 {
        engine.tick();
    }

    // Target tick 5; the duplicate's first event is at tick 6
    engine.chronoport(unit, 5).unwrap();

    // Now there are two linked copies of the unit
    let duplicates = engine.get_same_name_entities(unit);
    assert_eq!(duplicates.len(), 2);
}
```

## Lifecycle States

The Rust event history uses these lifecycle states:

- `Unborn`: Empty slot or not yet scheduled
- `Prebirth`: Scheduled to appear (e.g., destination of chronoport)
- `Born`: Normal active state
- `Chronoporting`: Mid-time-travel
- `Dead`: Destroyed

## Time Window Constraints

Chronoport operations can be constrained to a time window:

```rust
// Allow chronoport up to 100 ticks in the past, 50 ticks in the future
engine.set_time_window(Some(100), Some(50));
```

## Applications

Beyond games, these patterns are useful for:

- **Simulation debugging**: Add past observation waves to inspect state
- **What-if analysis**: Fork timelines, apply different decisions, compare
- **Undo/redo systems**: Position-based state views without explicit snapshots
- **Distributed consensus**: Multiple nodes as waves at different timestamps

## Examples

Run the examples with:

```bash
cargo run --example basic
cargo run --example paradox
cargo run --example timewave_sync
cargo run --example time_window
```

## License

MIT
