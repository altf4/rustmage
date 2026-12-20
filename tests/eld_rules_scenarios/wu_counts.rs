use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const OWN_PERMANENTS: CountFilter = CountFilter {
    zone: CountZone::Battlefield,
    relation: 0,
    kind: 0,
    exclude: 0,
    subtype: None,
    basic: false,
    other: false,
    cards_only: false,
};
const TYPES: StatValue = StatValue::CardTypesUnion(&[
    OWN_PERMANENTS,
    CountFilter {
        zone: CountZone::Graveyard,
        cards_only: true,
        ..OWN_PERMANENTS
    },
]);

#[test]
fn type_union_tracks_control_on_the_field_and_ownership_in_the_graveyard() {
    let p = Player::P1;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Forest", Zone::Battlefield);
    put(&mut g, p, "Forest", Zone::Graveyard);
    put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    put(&mut g, p.other(), "Divination", Zone::Graveyard);
    put(&mut g, p, "Shock", Zone::Hand);
    let artifact = put(&mut g, p.other(), "Short Bow", Zone::Battlefield);
    let types = |g: &Game| g.stat_value(TYPES, g.object_ref(source), p);
    assert_eq!(types(&g), 2);
    g.change_controller(g.object_ref(artifact), p);
    assert_eq!(types(&g), 3);
    g.move_object(artifact, Zone::Graveyard);
    assert_eq!(types(&g), 2);
    put(&mut g, p, "Shock", Zone::Graveyard);
    assert_eq!(types(&g), 3);
}

const UNLIMITED: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::PlayersNoMaximumHandSize],
    }],
    ..CardRules::EMPTY
};
const FIXED: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::MaximumHandSize(5)],
    }],
    ..CardRules::EMPTY
};
#[test]
fn one_unlimited_source_interleaves_with_independent_finite_setters() {
    let bow = Card::from_name("Short Bow").unwrap();
    let _guard = fixture_rules::activate(&[(Card::GrizzlyBears, &UNLIMITED), (bow, &FIXED)]);
    let p = Player::P0;
    let mut g = scenario(p);
    spawn(&mut g, p, bow, Zone::Battlefield);
    let both = spawn(&mut g, p.other(), Card::GrizzlyBears, Zone::Battlefield);
    let limits = |g: &Game| [p, p.other()].map(|seat| g.maximum_hand_size(seat));
    assert_eq!(limits(&g), [None, None]);
    let later = spawn(&mut g, p.other(), bow, Zone::Battlefield);
    assert_eq!(limits(&g), [None, Some(5)]);
    g.change_controller(g.object_ref(later), p);
    assert_eq!(limits(&g), [Some(5), None]);
    let saved = g.snapshot();
    g.move_object(both, Zone::Hand);
    assert_eq!(limits(&g), [Some(5), Some(7)]);
    g.restore(&saved).unwrap();
    assert_eq!(limits(&g), [Some(5), None]);
    assert_eq!(
        g.observe(p).hand_size_timeline,
        g.observe(p.other()).hand_size_timeline
    );
}

const THRESHOLD: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CounterThresholdCrossed {
            kind: CounterKind::Hour,
            threshold: 12,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};
#[test]
fn independent_named_counters_trigger_once_when_crossing_twelve() {
    let _guard = fixture_rules::activate(&[(Card::GrizzlyBears, &THRESHOLD)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let id = spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
    let place = |g: &mut Game, kind, amount| {
        g.effect_counter(id, kind, amount, replacements::ResumeMode::Pending);
        assert!(!g.advance_replacements(false));
    };
    place(&mut g, CounterKind::Knowledge, 12);
    place(&mut g, CounterKind::Hour, 11);
    g.prepare_triggers();
    assert!(g.state.stack.is_empty());
    place(&mut g, CounterKind::Hour, 2);
    place(&mut g, CounterKind::Hour, 1);
    g.prepare_triggers();
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(g.counter_count(id, CounterKind::Hour), 14);
    assert_eq!(g.counter_count(id, CounterKind::Knowledge), 12);
    g.move_object(id, Zone::Hand);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 21);
    assert_eq!(g.counter_count(id, CounterKind::Hour), 0);
    assert_eq!(g.counter_count(id, CounterKind::Knowledge), 0);
}
