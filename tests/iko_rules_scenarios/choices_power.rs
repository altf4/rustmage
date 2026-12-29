//! Signed aggregate target power and exact surviving target groups.
use super::choices_common::*;
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const GRAVE: TargetRule = TargetRule::in_your_graveyard(1);
const fn recovery(min: u16, max: usize) -> TargetPlan {
    TargetPlan::Single(TargetSpec {
        rule: TargetRule::Grouped {
            base: &GRAVE,
            constraint: TargetGroupConstraint::TotalPowerAtMost(10),
        },
        min,
        max,
    })
}
const RECOVER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: recovery(0, usize::MAX),
        program: &[Instruction::all_targets(TargetMove::Battlefield(
            ReturnSpec::OWNER,
        ))],
    }],
    ..CardRules::EMPTY
};
const PAIR: CardRules = CardRules {
    effect: Effect::Spell(
        recovery(2, 2),
        &[Instruction::all_targets(TargetMove::Battlefield(
            ReturnSpec::OWNER,
        ))],
    ),
    ..CardRules::EMPTY
};
const HUGE: CardRules = CardRules {
    effect: Effect::Creature(11, 4),
    ..CardRules::EMPTY
};
const NEGATIVE: CardRules = CardRules {
    effect: Effect::Creature(-1, 4),
    ..CardRules::EMPTY
};
const ZERO: CardRules = CardRules {
    effect: Effect::Creature(0, 2),
    ..CardRules::EMPTY
};

fn select(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}
fn trigger(g: &mut Game, p: Player) {
    let source = spawn(g, p, Card::GrizzlyBears, Zone::Hand);
    cast(g, source, None);
    resolve(g);
}

#[test]
fn signed_budget_allows_an_over_limit_prefix_but_not_an_over_limit_finish() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &RECOVER),
        (Card::HillGiant, &HUGE),
        (Card::from_name("Bear Cub").unwrap(), &NEGATIVE),
        (Card::from_name("Savannah Lions").unwrap(), &ZERO),
    ]);
    let p = Player::P1;
    let mut g = scenario(p);
    let large = put(&mut g, p, "Hill Giant", Zone::Graveyard);
    let negative = put(&mut g, p, "Bear Cub", Zone::Graveyard);
    let zero = [0; 2].map(|_| put(&mut g, p, "Savannah Lions", Zone::Graveyard));
    let excess = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    let foreign = put(&mut g, p.other(), "Bear Cub", Zone::Graveyard);
    trigger(&mut g, p);
    let mut none = g.clone();
    act(&mut none, Action::FinishTargets);
    settle(&mut none);
    assert_eq!(none.object_view(large).zone, Zone::Graveyard);
    reject(&mut g, select(foreign));
    branch(&mut g, select(large));
    reject(&mut g, select(large));
    reject(&mut g, Action::FinishTargets);
    for card in zero {
        act(&mut g, select(card));
    }
    reject(&mut g, select(excess));
    reject(&mut g, Action::FinishTargets);
    act(&mut g, select(negative));
    reject(&mut g, select(excess));
    branch(&mut g, Action::FinishTargets);
    let mut stale = g.clone();
    stale.move_object(negative, Zone::Exile);
    stale.move_object(negative, Zone::Graveyard);
    settle(&mut stale);
    settle(&mut g);
    for card in [large, negative, zero[0], zero[1]] {
        assert_eq!(g.object_view(card).zone, Zone::Battlefield);
        assert_eq!(stale.object_view(card).zone, Zone::Graveyard);
    }
}

#[test]
fn changing_characteristic_power_invalidates_the_whole_surviving_group() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &RECOVER)]);
    let p = Player::P0;
    let mut g = scenario(p);
    for _ in 0..7 {
        put(&mut g, p, "Forest", Zone::Battlefield);
    }
    let variable = put(&mut g, p, "Ashaya, Soul of the Wild", Zone::Graveyard);
    let fixed = put(&mut g, p, "Hill Giant", Zone::Graveyard);
    trigger(&mut g, p);
    assert_eq!(g.stats(variable).power, 7);
    act(&mut g, select(variable));
    act(&mut g, select(fixed));
    act(&mut g, Action::FinishTargets);
    let mut grows = g.clone();
    put(&mut grows, p, "Forest", Zone::Battlefield);
    assert_eq!(grows.stats(variable).power, 8);
    let mut one = grows.clone();
    one.move_object(fixed, Zone::Exile);
    settle(&mut one);
    assert_eq!(one.object_view(variable).zone, Zone::Battlefield);
    settle(&mut grows);
    settle(&mut g);
    for card in [variable, fixed] {
        assert_eq!(grows.object_view(card).zone, Zone::Graveyard);
        assert_eq!(g.object_view(card).zone, Zone::Battlefield);
    }
}

#[test]
fn mandatory_group_reserves_enough_slots_to_offset_the_large_target() {
    let _rules = fixture_rules::activate(&[
        (Card::Divination, &PAIR),
        (Card::HillGiant, &HUGE),
        (Card::from_name("Bear Cub").unwrap(), &NEGATIVE),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Divination", Zone::Hand);
    let large = put(&mut g, p, "Hill Giant", Zone::Graveyard);
    let small = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    reject(&mut g, Action::AnnounceCast { card: spell });
    let negative = put(&mut g, p, "Bear Cub", Zone::Graveyard);
    act(&mut g, Action::AnnounceCast { card: spell });
    act(&mut g, select(large));
    reject(&mut g, select(small));
    act(&mut g, select(negative));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(large).zone, Zone::Battlefield);
    assert_eq!(g.object_view(negative).zone, Zone::Battlefield);
}
