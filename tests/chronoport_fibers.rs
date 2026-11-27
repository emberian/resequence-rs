use resequence::{Engine, EntityId, EntityState, LifecycleState, NameId, Tick};

#[derive(Clone, Default)]
struct Payload(u32);

impl EntityState for Payload {}

// Include scheduled and inactive entities. The same-name index only starts
// tracking a name when it is first linked by a chronoport.
fn fiber(engine: &Engine<Payload>, name: NameId) -> Vec<EntityId> {
    let mut ids: Vec<_> = engine
        .timeline
        .iter()
        .filter_map(|(&id, entity)| (entity.name_id == name).then_some(id))
        .collect();
    ids.sort_by_key(|id| id.0);
    ids
}

type Observation = Option<(Tick, LifecycleState, u32)>;

fn observe(engine: &Engine<Payload>, id: EntityId, tick: Tick) -> Observation {
    engine
        .timeline
        .get_event_at(id, tick)
        .map(|event| (event.timestamp, event.lifecycle, event.state.0))
}

// Quantify over every subset of the payloads used by this example.
fn latest_answers(engine: &Engine<Payload>, name: NameId) -> Vec<(bool, bool)> {
    let stored: Vec<_> = engine
        .timeline
        .iter()
        .filter(|(_, entity)| entity.name_id == name)
        .map(|(_, entity)| entity.latest_event().unwrap().state.0)
        .collect();
    (0_u8..8)
        .map(|mask| {
            let accepts = |value: &u32| {
                let bit = [7, 44, 91].iter().position(|p| p == value).unwrap();
                mask & (1 << bit) != 0
            };
            (stored.iter().any(accepts), stored.iter().all(accepts))
        })
        .collect()
}

#[test]
fn chronoport_splits_the_name_fiber_and_updates_two_event_histories() {
    use LifecycleState::{Born, Chronoporting, Prebirth};

    let mut engine = Engine::new();
    let source = engine.spawn(Payload(7));
    let bystander = engine.spawn(Payload(44));
    let name = engine.timeline.get(source).unwrap().name_id;
    let other_name = engine.timeline.get(bystander).unwrap().name_id;

    // The copy receives the latest stored payload, even if its timestamp
    // follows both departure and arrival.
    engine.timeline.add_event(source, 30, Payload(91)).unwrap();
    engine.tick_by(10);
    assert_eq!(fiber(&engine, name), [source]);
    assert_eq!(observe(&engine, source, 10), Some((0, Born, 7)));
    let other_fiber = fiber(&engine, other_name);
    let before = [name, other_name].map(|n| latest_answers(&engine, n));

    let copy = engine.chronoport(source, 5).unwrap();
    assert_ne!(source, copy);
    let copies = fiber(&engine, name);
    assert_eq!(copies, [source, copy]);
    assert_eq!(fiber(&engine, other_name), other_fiber);
    assert_eq!(
        [name, other_name].map(|n| latest_answers(&engine, n)),
        before
    );

    for tick in [0, 5, 6, 9, 10, 11, 29, 30, 31] {
        let source_read = if tick < 10 {
            Some((0, Born, 7))
        } else if tick < 30 {
            Some((10, Chronoporting, 91))
        } else {
            Some((30, Born, 91))
        };
        let copy_read = (tick >= 6).then_some((6, Prebirth, 91));
        assert_eq!(observe(&engine, source, tick), source_read);
        assert_eq!(observe(&engine, copy, tick), copy_read);
        assert_eq!(observe(&engine, bystander, tick), Some((0, Born, 44)));
    }

    // With ID predicates, an old witness survives insertion. With event
    // predicates, the sole Born witness at the departure tick disappears.
    assert!(copies.iter().any(|&id| id == source));
    assert!(!copies.iter().all(|&id| id == source));
    assert!(!copies
        .iter()
        .any(|&id| matches!(observe(&engine, id, 10), Some((_, Born, _)))));
}

#[test]
fn departure_marker_does_not_shadow_an_existing_event_at_the_same_tick() {
    use LifecycleState::{Born, Chronoporting};

    let mut engine = Engine::new();
    let source = engine.spawn(Payload(7));
    engine.tick_by(10);
    engine.set_state(source, Payload(8)).unwrap();
    engine.chronoport(source, 5).unwrap();
    let entity = engine.timeline.get(source).unwrap();
    assert!(entity
        .events()
        .any(|e| e.timestamp == 10 && e.lifecycle == Chronoporting));
    assert_eq!(observe(&engine, source, 10), Some((10, Born, 8)));
}
