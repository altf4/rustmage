//! Exact reincarnations, name changes and entry replacement choices during resolution.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const GRAVE_CREATURE: TargetRule = TargetRule::Object {
    zone: TargetZone::Graveyard,
    kinds: 1,
    relation: 0,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};
const RETURN: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(GRAVE_CREATURE)),
        &[Instruction::ReturnTargetAndGainToughness],
    ),
    ..CardRules::EMPTY
};
const ENTREE: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::PlusOne, 2)],
        entry_choice: Some(EntryChoiceKind::Color),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn returning_a_creature_gains_its_actual_toughness_after_every_as_entry_choice() {
    let _rules =
        fixture_rules::activate(&[(Card::Divination, &RETURN), (Card::GrizzlyBears, &ENTREE)]);
    let p = Player::P0;
    let mut root = scenario(p);
    let subject = spawn(&mut root, p, Card::GrizzlyBears, Zone::Graveyard);
    let other = spawn(&mut root, p.other(), Card::GrizzlyBears, Zone::Graveyard);
    let spell = spawn(&mut root, p, Card::Divination, Zone::Hand);
    assert_eq!(root.object_view(subject).toughness, 2);
    act(&mut root, Action::AnnounceCast { card: spell });
    reject(
        &mut root,
        Action::ChooseTarget {
            target: Target::Card(other),
        },
    );
    act(
        &mut root,
        Action::ChooseTarget {
            target: Target::Card(subject),
        },
    );
    if root.legal_actions().contains(&Action::FinishTargets) {
        act(&mut root, Action::FinishTargets);
    }
    if root.state.announcing.is_some() {
        pay(&mut root);
    }
    let old_life = root.state.players[p.index()].life;
    let mut stale = root.clone();
    stale.move_object(subject, Zone::Exile);
    stale.move_object(subject, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.state.players[p.index()].life, old_life);
    assert_eq!(stale.object_view(subject).zone, Zone::Graveyard);
    pass_pair(&mut root);
    assert_eq!(root.state.players[p.index()].life, old_life);
    let point = root.snapshot();
    let mut raw = root.clone();
    let mut indexed = root.clone();
    drop(root);
    let color = Action::ChooseEntryValue {
        value: EntryChoiceValue::Color(ChoiceColor::Blue),
    };
    let index = raw
        .legal_actions()
        .iter()
        .position(|a| a == &color)
        .unwrap();
    act(&mut raw, color);
    indexed.apply_index(p, indexed.revision(), index).unwrap();
    settle(&mut raw);
    settle(&mut indexed);
    assert_eq!(raw.snapshot(), indexed.snapshot());
    assert_eq!(raw.object_view(subject).zone, Zone::Battlefield);
    assert_eq!(raw.stats(subject).toughness, 4);
    assert_eq!(raw.state.players[p.index()].life, old_life + 4);
    indexed.restore(&point).unwrap();
    assert_eq!(indexed.snapshot(), point);
}

const ANY_PERMANENT: TargetRule = TargetRule::Object {
    zone: TargetZone::Battlefield,
    kinds: 0,
    relation: -1,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};
const UNTAP: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        sorcery: true,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
            base: &ANY_PERMANENT,
            predicate: &TargetPredicate::WithoutName("Goblin Piker"),
        })),
        program: &[Instruction::Untap],
    }],
    ..CardRules::EMPTY
};
fn activate(game: &mut Game, source: CardId, target: CardId) {
    choose(
        game,
        |a| matches!(a, Action::Activate { card, ability:0, target:Some(Target::Card(id)), .. } if *card==source && *id==target),
    );
}
#[test]
fn name_restrictions_exclude_every_matching_name_even_after_an_in_place_copy() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &UNTAP)]);
    let p = Player::P1;
    let mut root = scenario(p);
    let source = spawn(&mut root, p, Card::GrizzlyBears, Zone::Battlefield);
    let legal = put(&mut root, p.other(), "Hill Giant", Zone::Battlefield);
    let a = spawn(&mut root, p, Card::GoblinPiker, Zone::Battlefield);
    let b = spawn(&mut root, p.other(), Card::GoblinPiker, Zone::Battlefield);
    for forbidden in [a, b] {
        assert!(!root.legal_actions().iter().any(|act|matches!(act,Action::Activate{card,target:Some(Target::Card(id)),..} if *card==source && *id==forbidden)));
    }
    let mut self_target = root.clone();
    activate(&mut self_target, source, source);
    assert!(self_target.object_view(source).tapped);
    settle(&mut self_target);
    assert!(!self_target.object_view(source).tapped);
    root.tap_objects_as(p.other(), &[legal]);
    activate(&mut root, source, legal);
    let mut renamed = root.clone();
    renamed.apply_temporary_copy(
        renamed.object_ref(legal),
        CopyRecipe::new(Card::GoblinPiker),
        CopyDeadline::Permanent,
    );
    settle(&mut renamed);
    assert!(renamed.object_view(legal).tapped);
    settle(&mut root);
    assert!(!root.object_view(legal).tapped);
}
