//! Counter changes caused by damage prevention are part of the same damage batch.
use crate::support::*;
use crate::thb::branch;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const GROW: ReplacementSpec =
    ReplacementSpec::PreventSelfCreatureCombatDamageWithCounterPerSource(CounterKind::PlusOne);
const SHRINK: ReplacementSpec =
    ReplacementSpec::PreventSelfDamageAndRemoveCounters(CounterKind::PlusOne);
const ARMORED: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, GROW)],
    }],
    extras: &CardExtras {
        replacement_effects: &[GROW],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const COUNTER_SHIELD: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, SHRINK)],
    }],
    extras: &CardExtras {
        replacement_effects: &[SHRINK],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn hit(
    game: &Game,
    dealer: CardId,
    target: CardId,
    amount: i128,
    combat: bool,
    preventable: bool,
) -> DamageEvent {
    DamageEvent {
        source: game.damage_source(dealer),
        target: Target::Card(target),
        amount,
        combat,
        preventable,
    }
}

#[test]
fn one_counter_per_creature_including_unpreventable_damage_but_never_for_fights() {
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &ARMORED)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let hydra = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let first = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let second = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let hits = [
        hit(&g, first, hydra, 7, true, true),
        hit(&g, first, hydra, 1, true, false),
        hit(&g, second, hydra, 2, true, true),
        hit(&g, second, hydra, 1, false, true),
    ];
    let mut doubled = g.clone();
    put(&mut doubled, p, "Doubling Season", Zone::Battlefield);
    for (game, total) in [(&mut g, 2), (&mut doubled, 4)] {
        game.apply_damage_batch(&hits);
        game.advance_replacements(true);
        assert_eq!(game.object_view(hydra).damage, 2);
        assert_eq!(game.counter_count(hydra, CounterKind::PlusOne), total);
        assert!(game.state.stack.is_empty());
    }
    let mut lethal = scenario(p);
    let target = put(&mut lethal, p, "Hill Giant", Zone::Battlefield);
    let dealer = put(&mut lethal, p.other(), "Bear Cub", Zone::Battlefield);
    lethal.apply_damage_batch(&[hit(&lethal, dealer, target, 5, true, false)]);
    lethal.advance_replacements(true);
    lethal.state_based_actions();
    assert_eq!(lethal.object_view(target).zone, Zone::Battlefield);
    assert_eq!(lethal.object_view(target).damage, 5);
    assert_eq!(stats(&lethal, target), (6, 6));
}

#[test]
fn all_simultaneous_damage_is_covered_even_when_the_first_hit_exhausts_the_pool() {
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &COUNTER_SHIELD)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let hydra = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let first = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let second = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    g.add_counter(hydra, CounterKind::PlusOne, 3);
    let mut unpreventable = g.clone();
    unpreventable.apply_damage_batch(&[hit(&unpreventable, first, hydra, 2, false, false)]);
    unpreventable.advance_replacements(true);
    assert_eq!(unpreventable.counter_count(hydra, CounterKind::PlusOne), 1);
    assert_eq!(unpreventable.object_view(hydra).damage, 2);
    unpreventable.state_based_actions();
    assert_eq!(unpreventable.object_view(hydra).zone, Zone::Graveyard);
    g.apply_damage_batch(&[
        hit(&g, first, hydra, 4, true, true),
        hit(&g, second, hydra, 2, true, true),
    ]);
    g.advance_replacements(false);
    assert_eq!(g.counter_count(hydra, CounterKind::PlusOne), 0);
    assert_eq!(g.object_view(hydra).damage, 0);
    g.state_based_actions();
    g.prepare_triggers();
    assert_eq!(g.object_view(hydra).zone, Zone::Graveyard);
    assert!(g.state.stack.is_empty());
}

#[test]
fn competing_combat_prevention_orders_and_partial_counter_receipts_survive_restore() {
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &COUNTER_SHIELD)]);
    let p = Player::P1;
    let mut g = scenario(p.other());
    let hydra = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let first = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let second = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let source = g.object_ref(hydra);
    g.add_counter(hydra, CounterKind::PlusOne, 6);
    g.grant_keyword_effects(&[hydra], source, Keywords::PREVENT_COMBAT_TO);
    g.apply_damage_batch(&[
        hit(&g, first, hydra, 3, true, true),
        hit(&g, second, hydra, 2, true, true),
    ]);
    g.advance_replacements(true);
    let remove = Action::ChooseReplacement { source, ability: 0 };
    let block = Action::ChooseDamagePrevention {
        source,
        prevention: DamagePreventionKind::CombatToRecipient,
    };
    assert_eq!(g.actor(), Some(p));
    reject(&mut g, Action::ChooseReplacement { source, ability: 1 });
    let mut other = g.clone();
    branch(&mut g, remove.clone());
    assert_eq!(g.counter_count(hydra, CounterKind::PlusOne), 6);
    assert_eq!(
        g.observe(p.other())
            .replacement_choice
            .unwrap()
            .damage_counter_removals,
        [(source, CounterKind::PlusOne, 3)]
    );
    branch(&mut g, block.clone());
    assert_eq!(g.counter_count(hydra, CounterKind::PlusOne), 3);
    branch(&mut other, block);
    branch(&mut other, remove);
    assert_eq!(other.counter_count(hydra, CounterKind::PlusOne), 4);
    assert_eq!(g.object_view(hydra).damage, 0);
    assert_eq!(other.object_view(hydra).damage, 0);
}
