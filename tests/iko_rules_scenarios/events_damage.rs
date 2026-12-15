//! Power-based lethality, excess before prevention, and controlled sources.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const PREVENT: ReplacementSpec = ReplacementSpec::PreventSelfNoncombatDamageWithCounters;
const CONVERT: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, PREVENT)],
    }],
    extras: &CardExtras {
        replacement_effects: &[PREVENT],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const SHIELD: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::PreventOpposingCreatureDamageThisTurn],
    ),
    ..CardRules::EMPTY
};
const LETHAL: CardRules = CardRules {
    effect: Effect::Creature(7, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ControlledCreaturesLethalByPower],
    }],
    ..CardRules::EMPTY
};
const TALL: CardRules = CardRules {
    effect: Effect::Creature(1, 5),
    ..CardRules::EMPTY
};
const ZERO: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    ..CardRules::EMPTY
};
const STRONG: CardRules = CardRules {
    effect: Effect::Creature(6, 2),
    ..CardRules::EMPTY
};
const SPILL: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::DamageTargetExcessToController(4)],
    ),
    ..CardRules::EMPTY
};
const BITE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::creature_you_control()),
            TargetSpec::one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 1,
                relation: 1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
        ]),
        &[Instruction::PowerDamageWithTrample {
            source: 0,
            recipient: 1,
        }],
    ),
    ..CardRules::EMPTY
};

fn hit(g: &mut Game, source: CardId, target: Target, combat: bool, preventable: bool) {
    g.apply_damage_batch(&[DamageEvent {
        source: g.damage_source(source),
        target,
        amount: 1,
        combat,
        preventable,
    }]);
    assert!(!g.advance_replacements(false));
    g.state_based_actions();
}

#[test]
fn only_actual_noncombat_prevention_places_counters_through_replacements() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &CONVERT)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let recipient = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    put(&mut g, p.other(), "Doubling Season", Zone::Battlefield);
    let source = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    hit(&mut g, source, Target::Card(recipient), true, true);
    hit(&mut g, source, Target::Card(recipient), false, false);
    assert_eq!(g.object_view(recipient).damage, 2);
    assert_eq!(stats(&g, recipient), (1, 3));
    let spell = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(recipient)));
    let mut prohibited = g.clone();
    prohibited.state.damage_prevention_prohibited = true;
    settle(&mut prohibited);
    assert_eq!(prohibited.object_view(recipient).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.object_view(recipient).damage, 2);
    assert_eq!(stats(&g, recipient), (5, 7));
    assert_eq!(g.counter_count(recipient, CounterKind::PlusOne), 4);
}

#[test]
fn a_simultaneous_hit_can_land_while_another_becomes_counters_before_lethal_checks() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &CONVERT)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let recipient = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let creature = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let target = Target::Card(recipient);
    let events = [
        DamageEvent {
            source: g.damage_source(creature),
            target,
            amount: 3,
            combat: true,
            preventable: true,
        },
        DamageEvent {
            source: g.damage_source(other),
            target,
            amount: 2,
            combat: false,
            preventable: true,
        },
    ];
    g.apply_damage_batch(&events);
    assert!(!g.advance_replacements(false));
    g.state_based_actions();
    assert_eq!(g.object_view(recipient).zone, Zone::Battlefield);
    assert_eq!(g.object_view(recipient).damage, 3);
    assert_eq!(stats(&g, recipient), (3, 5));
}

#[test]
fn opposing_creature_prevention_checks_the_dealer_at_damage_time_and_expires() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &SHIELD)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, spell, None);
    settle(&mut g);
    let late = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let recipient = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let land = put(&mut g, p.other(), "Island", Zone::Battlefield);
    for target in [
        Target::Player(p),
        Target::Player(p.other()),
        Target::Card(recipient),
    ] {
        hit(&mut g, late, target, false, true);
        hit(&mut g, late, target, true, true);
    }
    assert_eq!((g.state.players[0].life, g.state.players[1].life), (20, 20));
    assert_eq!(g.object_view(recipient).damage, 0);
    hit(&mut g, late, Target::Player(p), false, false);
    hit(&mut g, land, Target::Player(p), false, true);
    assert_eq!(g.state.players[1].life, 18);
    g.state.objects[late as usize].controller = p;
    hit(&mut g, late, Target::Card(recipient), false, true);
    assert_eq!(g.object_view(recipient).damage, 1);
    g.state.objects[late as usize].controller = p.other();
    g.finish_cleanup();
    hit(&mut g, late, Target::Player(p), false, true);
    assert_eq!(g.state.players[1].life, 17);
}

#[test]
fn lethal_power_is_live_for_marked_damage_but_never_replaces_zero_toughness() {
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &LETHAL),
        (Card::GrizzlyBears, &TALL),
        (Card::from_name("Bear Cub").unwrap(), &ZERO),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let dealer = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let tall = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let zero = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    hit(&mut g, dealer, Target::Card(tall), false, true);
    assert_eq!(g.object_view(tall).zone, Zone::Battlefield);
    let provider = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    g.state_based_actions();
    assert_eq!(g.object_view(tall).zone, Zone::Graveyard);
    assert_eq!(g.object_view(zero).zone, Zone::Battlefield);
    hit(&mut g, dealer, Target::Card(zero), false, true);
    assert_eq!(g.object_view(zero).zone, Zone::Graveyard);
    hit(&mut g, provider, Target::Card(dealer), false, true);
    assert_eq!(g.object_view(dealer).zone, Zone::Battlefield);
    let mut weakened = g.clone();
    weakened.state.objects[provider as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
    weakened.add_counter(provider, CounterKind::MinusOne, 3);
    weakened.state_based_actions();
    assert_eq!(weakened.object_view(provider).zone, Zone::Graveyard);
}

#[test]
fn a_provider_departure_rechecks_existing_marks_and_both_excess_and_trample_use_power() {
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &LETHAL),
        (Card::GrizzlyBears, &STRONG),
        (Card::Shock, &SPILL),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let provider = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let target = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let attacker = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    g.add_counter(attacker, CounterKind::Trample, 1);
    g.state.objects[target as usize].damage = 1;
    assert_eq!(g.lethal_assignment(g.damage_source(attacker), target), 5);
    let mut touch = g.clone();
    touch.add_counter(attacker, CounterKind::Deathtouch, 1);
    assert_eq!(
        touch.lethal_assignment(touch.damage_source(attacker), target),
        1
    );
    let spell = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(target)));
    let mut ordinary = g.clone();
    ordinary.move_object(provider, Zone::Exile);
    settle(&mut ordinary);
    assert_eq!(ordinary.state.players[1].life, 17);
    assert_eq!(ordinary.object_view(target).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.state.players[1].life, 20);
    assert_eq!(g.object_view(target).damage, 5);
    g.move_object(provider, Zone::Exile);
    g.state_based_actions();
    assert_eq!(g.object_view(target).zone, Zone::Graveyard);
}

#[test]
fn power_damage_requires_both_live_targets_and_splits_before_prevention_only_with_trample() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &STRONG), (Card::Shock, &BITE)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let dealer = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let recipient = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    g.state.objects[recipient as usize].damage = 1;
    g.add_counter(dealer, CounterKind::Lifelink, 1);
    let spell = put(&mut g, p, "Shock", Zone::Hand);
    announce(
        &mut g,
        spell,
        &[Target::Card(dealer), Target::Card(recipient)],
    );
    for id in [dealer, recipient] {
        let mut stale = g.clone();
        stale.move_object(id, Zone::Exile);
        stale.move_object(id, Zone::Battlefield);
        settle(&mut stale);
        assert_eq!(
            (stale.state.players[0].life, stale.state.players[1].life),
            (20, 20)
        );
    }
    let mut plain = g.clone();
    settle(&mut plain);
    assert_eq!(
        (plain.state.players[0].life, plain.state.players[1].life),
        (26, 20)
    );
    g.add_counter(dealer, CounterKind::Trample, 1);
    let mut shield = g.clone();
    shield.add_counter(recipient, CounterKind::Shield, 1);
    settle(&mut shield);
    assert_eq!(
        (shield.state.players[0].life, shield.state.players[1].life),
        (24, 16)
    );
    assert_eq!(shield.object_view(recipient).damage, 1);
    let mut touch = g.clone();
    touch.add_counter(dealer, CounterKind::Deathtouch, 1);
    settle(&mut touch);
    assert_eq!(
        (touch.state.players[0].life, touch.state.players[1].life),
        (26, 15)
    );
    settle(&mut g);
    assert_eq!((g.state.players[0].life, g.state.players[1].life), (26, 16));
    assert_eq!(g.object_view(recipient).zone, Zone::Graveyard);
}
