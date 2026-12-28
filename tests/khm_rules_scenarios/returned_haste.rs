//! A successful return and its two subsequent effects concern the new battlefield object.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};
const RETURN: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Graveyard,
            kinds: 1,
            relation: 0,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        &[
            Instruction::CaptureEntryResult,
            Instruction::ReturnTargets(ReturnSpec::OWNER),
            Instruction::PutEntryResultCountersIfKinds {
                kinds: u16::MAX,
                kind: CounterKind::PlusOne,
                amount: 1,
            },
            Instruction::GrantEntryResultKeywordsUntilNextTurn(Keywords::HASTE),
        ],
    ),
    ..CardRules::EMPTY
};
const NO_ENTRY: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::NonlandEntryFromGraveyardOrLibraryProhibited],
    }],
    ..CardRules::EMPTY
};
fn next(g: &mut Game) {
    g.begin_step(Step::End);
    g.give_priority();
    act(g, Action::Pass);
    act(g, Action::Pass);
}
#[test]
fn the_new_entrant_gains_a_counter_then_haste_through_only_the_resolving_players_next_turn() {
    let p = Player::P1;
    let _rules = fixture_rules::activate(&[(Card::Divination, &RETURN)]);
    let mut g = scenario(p);
    let target = put(&mut g, p, "Llanowar Elves", Zone::Graveyard);
    let grave = g.object_ref(target);
    let caster = spawn(&mut g, p, Card::Divination, Zone::Hand);
    cast(&mut g, caster, Some(Target::Card(target)));
    settle(&mut g);
    let returned = g.object_ref(target);
    assert_ne!(returned, grave);
    assert!(g.on_battlefield(target) && g.keywords(target).contains(Keywords::HASTE));
    assert_eq!(g.counter_count(target, CounterKind::PlusOne), 1);
    assert_eq!(stats(&g, target), (2, 2));
    let mana = g
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a,Action::ActivateMana{card,..}|Action::TapMana{card} if *card==target))
        .unwrap();
    let saved = g.snapshot();
    let mut tapped = g.clone();
    let position = tapped
        .legal_actions()
        .iter()
        .position(|a| a == &mana)
        .unwrap();
    tapped.apply_index(p, tapped.revision(), position).unwrap();
    act(&mut g, mana);
    assert_eq!(tapped.snapshot(), g.snapshot());
    tapped.restore(&saved).unwrap();
    assert!(!tapped.object_view(target).tapped);
    let bounce = put(&mut tapped, p, "Unsummon", Zone::Hand);
    cast(&mut tapped, bounce, Some(Target::Card(target)));
    settle(&mut tapped);
    cast(&mut tapped, target, None);
    settle(&mut tapped);
    assert_ne!(tapped.object_ref(target), returned);
    assert!(!tapped.keywords(target).contains(Keywords::HASTE));
    assert_eq!(tapped.counter_count(target, CounterKind::PlusOne), 0);
    next(&mut g);
    assert_eq!(g.state.active, p.other());
    assert!(g.keywords(target).contains(Keywords::HASTE));
    next(&mut g);
    assert_eq!(g.state.active, p);
    assert!(!g.keywords(target).contains(Keywords::HASTE));
    assert_eq!(g.counter_count(target, CounterKind::PlusOne), 1);
}
#[test]
fn an_illegal_target_or_a_prohibited_graveyard_return_produces_no_recipient() {
    let p = Player::P0;
    let blocker = Card::from_name("Leyline of Hope").unwrap();
    let _rules = fixture_rules::activate(&[(Card::Divination, &RETURN), (blocker, &NO_ENTRY)]);
    let mut g = scenario(p);
    let target = put(&mut g, p, "Bear Cub", Zone::Graveyard);
    let other = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let spell = spawn(&mut g, p, Card::Divination, Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(target)));
    let mut illegal = g.clone();
    illegal.move_object(target, Zone::Hand);
    illegal.move_object(target, Zone::Graveyard);
    settle(&mut illegal);
    spawn(&mut g, p.other(), blocker, Zone::Battlefield);
    settle(&mut g);
    for branch in [&g, &illegal] {
        assert_eq!(branch.object_view(target).zone, Zone::Graveyard);
        assert_eq!(branch.counter_count(target, CounterKind::PlusOne), 0);
        assert!(!branch.keywords(other).contains(Keywords::HASTE));
        assert_eq!(branch.counter_count(other, CounterKind::PlusOne), 0);
    }
}
