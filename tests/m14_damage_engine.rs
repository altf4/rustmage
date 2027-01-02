//! The replacement and the graveyard observer must agree about the damage dealer.
use crate::{forks::branch, passes, support::*};
use Player::{P0 as P, P1 as Q};
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const WATCHER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InZone {
            zone: TargetZone::Graveyard,
            event: &TriggerCondition::ControlledColorSpellOrPlaneswalkerDamagesOpponent(
                ChoiceColor::Red,
            ),
        },
        &[Instruction::ReturnSourceToHand(TargetZone::Graveyard)],
    )],
    ..CardRules::EMPTY
};

const BOOST: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(
            0,
            ReplacementSpec::ControlledColorSpellOrPlaneswalkerDamagePlus {
                color: ChoiceColor::Red,
                amount: 2,
            },
        )],
    }],
    ..CardRules::EMPTY
};

fn board(p: Player) -> (Game, CardId) {
    let mut g = scenario(p);
    let watcher = spawn(&mut g, p, Card::GrizzlyBears, Zone::Graveyard);
    spawn(&mut g, p, Card::HillGiant, Zone::Battlefield);
    (g, watcher)
}

#[test]
fn actual_spell_damage_to_an_opponent_returns_only_the_exact_graveyard_card() {
    let _rules =
        fixture_rules::activate(&[(Card::GrizzlyBears, &WATCHER), (Card::HillGiant, &BOOST)]);
    for p in [P, Q] {
        let (mut g, watcher) = board(p);
        let q = p.other();
        let rival = spawn(&mut g, q, Card::GrizzlyBears, Zone::Graveyard);
        let hand = spawn(&mut g, p, Card::GrizzlyBears, Zone::Hand);
        let spell = put(&mut g, p, "Shock", Zone::Hand);
        let exact = g.object_ref(watcher);

        let mut own = g.clone();
        cast(&mut own, spell, Some(Target::Player(p)));
        settle(&mut own);
        assert_eq!(own.state.players[p.index()].life, 16);
        assert_eq!(own.object_ref(watcher), exact);
        assert_eq!(own.object_view(rival).zone, Zone::Graveyard);

        let mut creature = g.clone();
        let target = put(&mut creature, q, "Aegis Turtle", Zone::Battlefield);
        cast(&mut creature, spell, Some(Target::Card(target)));
        settle(&mut creature);
        assert_eq!(creature.object_view(target).damage, 4);
        assert_eq!(creature.object_ref(watcher), exact);

        cast(&mut g, spell, Some(Target::Player(q)));
        let dealer = g.object_ref(spell);
        passes(&mut g);
        assert_eq!(g.state.players[q.index()].life, 16);
        assert_eq!(g.state.stack.len(), 1);
        let packet = &g.state.stack[0];
        assert_eq!(packet.source.unwrap().object, exact);
        let hit = packet.damage_event.unwrap();
        assert_eq!(
            (hit.dealer, hit.player, hit.amount, hit.combat),
            (Some(dealer), q, 4, false)
        );
        let mut stale = g.clone();
        stale.move_object(watcher, Zone::Exile);
        stale.move_object(watcher, Zone::Graveyard);
        settle(&mut stale);
        assert_eq!(stale.object_view(watcher).zone, Zone::Graveyard);
        act(&mut g, Action::Pass);
        branch(&mut g, Action::Pass);
        assert_eq!(g.object_view(watcher).zone, Zone::Hand);
        assert_eq!(g.object_view(hand).zone, Zone::Hand);
        assert_eq!(g.object_view(rival).zone, Zone::Graveyard);
    }
}

#[test]
fn delayed_damage_still_uses_the_resolved_spell_as_its_source() {
    let _rules =
        fixture_rules::activate(&[(Card::GrizzlyBears, &WATCHER), (Card::HillGiant, &BOOST)]);
    let (mut g, watcher) = board(P);
    let victim = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let spell = put(&mut g, P, "Searing Blood", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(victim)));
    passes(&mut g);
    assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
    assert_eq!(g.object_view(victim).zone, Zone::Graveyard);
    assert_eq!(g.object_view(watcher).zone, Zone::Graveyard);
    assert_eq!(g.state.players[1].life, 20);
    passes(&mut g);
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(g.state.stack[0].damage_event.unwrap().amount, 5);
    assert_eq!(g.state.players[1].life, 15);
    settle(&mut g);
    assert_eq!(g.object_view(watcher).zone, Zone::Hand);
}

#[test]
fn a_departed_walkers_combat_hit_qualifies_but_only_when_red_and_controlled() {
    let _rules =
        fixture_rules::activate(&[(Card::GrizzlyBears, &WATCHER), (Card::HillGiant, &BOOST)]);
    for (owner, name, zone, combat, applies) in [
        (P, "Chandra, Pyromaster", Zone::Battlefield, false, true),
        (P, "Chandra, Pyromaster", Zone::Battlefield, true, true),
        (Q, "Chandra, Pyromaster", Zone::Battlefield, false, false),
        (P, "Chandra, Pyromaster", Zone::Hand, false, false),
        (
            P,
            "Ajani, Caller of the Pride",
            Zone::Battlefield,
            false,
            false,
        ),
        (P, "Shivan Dragon", Zone::Battlefield, true, false),
        (P, "Shock", Zone::Graveyard, false, false),
        (P, "Giant Growth", Zone::Stack, false, false),
    ] {
        let (mut g, watcher) = board(P);
        let satyr = put(&mut g, P, "Satyr Firedancer", Zone::Battlefield);
        let survivor = put(&mut g, Q, "Aegis Turtle", Zone::Battlefield);
        let card = put(&mut g, owner, name, zone);
        let mut source = g.damage_source(card);
        if combat {
            source.facts.kinds |= CREATURE_KIND;
        }
        g.move_object(card, Zone::Exile);
        let make = |target| DamageEvent {
            source,
            target,
            amount: 1,
            combat,
            preventable: true,
        };
        g.apply_damage_batch(&[make(Target::Player(Q)), make(Target::Card(survivor))]);
        g.advance_replacements(true);
        g.give_priority();
        g.prepare_triggers();
        let amount = if applies { 3 } else { 1 };
        assert_eq!(g.state.players[1].life, 20 - amount, "{name}");
        assert_eq!(g.object_view(survivor).damage, amount, "{name}");
        assert_eq!(g.state.stack.len(), usize::from(applies), "{name}");
        if applies {
            let packet = &g.state.stack[0];
            assert_ne!(packet.source.unwrap().id, satyr);
            assert_eq!(packet.damage_event.unwrap().combat, combat);
        } else if name == "Giant Growth" {
            // The instant still qualifies for Firedancer regardless of its color.
            assert_eq!(g.state.pending, Pending::Targets { player: P });
            crate::forks::aim(&mut g, Target::Card(survivor));
            assert_eq!(g.state.stack[0].source.unwrap().id, satyr);
        }
        settle(&mut g);
        assert_eq!(
            g.object_view(survivor).damage,
            if name == "Giant Growth" { 2 } else { amount }
        );
        assert_eq!(
            g.object_view(watcher).zone,
            if applies { Zone::Hand } else { Zone::Graveyard }
        );
    }
}
