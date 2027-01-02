//! Heroic triggers are separate from the spell. Removal must recheck its targets.
use crate::{
    flows::{advance, attack},
    forks::{aim, branch},
    passes,
    support::*,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Exile, Graveyard, Hand};
use rustmage_core::{cards::*, engine::*};

fn target(id: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(id),
    }
}

#[test]
fn maneuvers_can_choose_zero_or_two_distinct_creatures_on_either_side() {
    for (name, size, keyword) in [
        ("Coordinated Assault", (3, 2), Keywords::FIRST_STRIKE),
        ("Cutthroat Maneuver", (3, 3), Keywords::LIFELINK),
    ] {
        let mut g = scenario(P);
        let ally = put(&mut g, P, "Bear Cub", Battlefield);
        let enemy = put(&mut g, Q, "Bear Cub", Battlefield);
        let extra = put(&mut g, P, "Bear Cub", Battlefield);
        let card = put(&mut g, P, name, Hand);
        act(&mut g, Action::AnnounceCast { card });
        let mut zero = g.clone();
        branch(&mut zero, Action::FinishTargets);
        pay(&mut zero);
        settle(&mut zero);
        assert_eq!(stats(&zero, ally), (2, 2));
        assert_eq!(zero.object_view(card).zone, Graveyard);
        branch(&mut g, target(ally));
        reject(&mut g, target(ally));
        act(&mut g, target(enemy));
        reject(&mut g, target(extra));
        pay(&mut g);
        let mut partial = g.clone();
        partial.move_object(enemy, Exile);
        partial.move_object(enemy, Battlefield);
        settle(&mut partial);
        assert_eq!(stats(&partial, ally), size);
        assert_eq!(stats(&partial, enemy), (2, 2));
        assert!(!partial.keywords(enemy).contains(keyword));
        settle(&mut g);
        for id in [ally, enemy] {
            assert_eq!(stats(&g, id), size);
            assert!(g.keywords(id).contains(keyword));
        }
        assert_eq!(stats(&g, extra), (2, 2));
        g.finish_cleanup();
        for id in [ally, enemy] {
            assert_eq!(stats(&g, id), (2, 2));
            assert!(!g.keywords(id).contains(keyword));
        }
    }
}

#[test]
fn assault_wins_combat_before_normal_damage_and_maneuver_gains_life_on_damage() {
    for (name, life) in [("Coordinated Assault", 20), ("Cutthroat Maneuver", 23)] {
        let mut g = scenario(P);
        let bear = put(&mut g, P, "Bear Cub", Battlefield);
        let giant = put(&mut g, Q, "Hill Giant", Battlefield);
        attack(&mut g, bear);
        passes(&mut g);
        act(
            &mut g,
            Action::Block {
                blocker: giant,
                attacker: bear,
            },
        );
        act(&mut g, Action::FinishBlockers);
        g.state.players[P.index()].mana = [8; 6];
        let trick = put(&mut g, P, name, Hand);
        announce(&mut g, trick, &[Target::Card(bear)]);
        settle(&mut g);
        passes(&mut g);
        assert_eq!(g.object_view(giant).zone, Graveyard);
        if life == 20 {
            assert_eq!(g.state.step, Step::FirstStrikeDamage);
            assert_eq!(g.object_view(bear).damage, 0);
        } else {
            assert_eq!(g.object_view(bear).zone, Graveyard);
        }
        assert_eq!(g.state.players[P.index()].life, life);
        advance(&mut g, |s| s.state.step == Step::Main2);
    }
}

#[test]
fn agent_makes_the_opponent_sacrifice_before_a_two_target_trick_resolves() {
    let mut g = scenario(P);
    let agent = put(&mut g, P, "Agent of the Fates", Battlefield);
    assert_eq!(stats(&g, agent), (3, 2));
    assert!(g.keywords(agent).contains(Keywords::DEATHTOUCH));
    let mut empty = g.clone();
    let growth = put(&mut empty, P, "Giant Growth", Hand);
    cast(&mut empty, growth, Some(Target::Card(agent)));
    assert_eq!(empty.state.stack.len(), 2);
    settle(&mut empty);
    assert_eq!(stats(&empty, agent), (6, 5));

    let enemy = put(&mut g, Q, "Hill Giant", Battlefield);
    let other = put(&mut g, Q, "Bear Cub", Battlefield);
    let trick = put(&mut g, P, "Cutthroat Maneuver", Hand);
    announce(&mut g, trick, &[Target::Card(agent), Target::Card(enemy)]);
    assert_eq!(g.state.stack.len(), 2);
    passes(&mut g);
    assert_eq!(g.actor(), Some(Q));
    assert_eq!(stats(&g, agent), (3, 2));
    let forbidden = g.object_ref(agent);
    reject(&mut g, Action::Sacrifice { object: forbidden });
    let object = g.object_ref(enemy);
    branch(&mut g, Action::Sacrifice { object });
    assert_eq!(g.object_view(enemy).zone, Graveyard);
    assert!(g.on_battlefield(other));
    settle(&mut g);
    assert_eq!(stats(&g, agent), (4, 3));
    assert!(g.keywords(agent).contains(Keywords::LIFELINK));
}

#[test]
fn tormented_hero_enters_tapped_and_gains_exactly_the_loss_caused_by_heroic() {
    for amount in [1, 2] {
        let mut g = scenario(P);
        if amount == 2 {
            put(&mut g, P, "Bloodletter of Aclazotz", Battlefield);
        }
        let hero = put(&mut g, P, "Tormented Hero", Hand);
        cast(&mut g, hero, None);
        settle(&mut g);
        assert!(g.object_view(hero).tapped);
        assert_eq!(stats(&g, hero), (2, 1));
        let spell = put(&mut g, P, "Coordinated Assault", Hand);
        announce(&mut g, spell, &[Target::Card(hero)]);
        passes(&mut g);
        assert_eq!(g.state.players[P.index()].life, 20 + amount);
        assert_eq!(g.state.players[Q.index()].life, 20 - amount);
        assert_eq!(stats(&g, hero), (2, 1));
        settle(&mut g);
        assert_eq!(stats(&g, hero), (3, 1));
    }
}

#[test]
fn labyrinth_champion_chooses_a_separate_damage_target_only_on_its_controllers_cast() {
    let mut g = scenario(P);
    let champion = put(&mut g, P, "Labyrinth Champion", Battlefield);
    let enemy = put(&mut g, Q, "Bear Cub", Battlefield);
    let mut opposing = g.clone();
    let other = put(&mut opposing, Q, "Giant Growth", Hand);
    act(&mut opposing, Action::Pass);
    cast(&mut opposing, other, Some(Target::Card(champion)));
    settle(&mut opposing);
    assert_eq!(stats(&opposing, champion), (5, 5));
    let spell = put(&mut g, P, "Giant Growth", Hand);
    cast(&mut g, spell, Some(Target::Card(champion)));
    let mut direct = g.clone();
    aim(&mut direct, Target::Player(Q));
    direct.move_object(champion, Exile);
    settle(&mut direct);
    assert_eq!(direct.state.players[Q.index()].life, 18);
    aim(&mut g, Target::Card(enemy));
    passes(&mut g);
    assert_eq!(g.object_view(enemy).zone, Graveyard);
    assert_eq!(stats(&g, champion), (2, 2));
    settle(&mut g);
    assert_eq!(stats(&g, champion), (5, 5));
}

#[test]
fn dark_betrayal_rechecks_black_even_on_a_multicolor_creature() {
    let mut g = scenario(P);
    let victim = put(&mut g, Q, "Sentry of the Underworld", Battlefield);
    let bear = put(&mut g, Q, "Bear Cub", Battlefield);
    let enchantment = put(&mut g, Q, "Whip of Erebos", Battlefield);
    let card = put(&mut g, P, "Dark Betrayal", Hand);
    act(&mut g, Action::AnnounceCast { card });
    for id in [bear, enchantment] {
        reject(&mut g, target(id));
    }
    aim(&mut g, Target::Card(victim));
    pay(&mut g);
    let mut changed = g.clone();
    changed.set_color_effects(&[victim], colors::WHITE, AnimationDuration::EndOfTurn);
    settle(&mut changed);
    assert!(changed.on_battlefield(victim));
    settle(&mut g);
    assert_eq!(g.object_view(victim).zone, Graveyard);
}

#[test]
fn eruption_and_revelry_use_last_control_and_deal_damage_even_if_destruction_fails() {
    for (name, legal, illegal, damage, indestructible) in [
        (
            "Peak Eruption",
            "Commercial District",
            "Blackcleave Cliffs",
            3,
            false,
        ),
        ("Destructive Revelry", "Mind Stone", "Bear Cub", 2, false),
        (
            "Destructive Revelry",
            "Erebos, God of the Dead",
            "Forest",
            2,
            true,
        ),
    ] {
        let mut g = scenario(P);
        let victim = put(&mut g, P, legal, Battlefield);
        let other = put(&mut g, Q, illegal, Battlefield);
        let card = put(&mut g, P, name, Hand);
        act(&mut g, Action::AnnounceCast { card });
        reject(&mut g, target(other));
        aim(&mut g, Target::Card(victim));
        pay(&mut g);
        let mut stale = g.clone();
        stale.move_object(victim, Exile);
        settle(&mut stale);
        for seat in [P, Q] {
            assert_eq!(stale.state.players[seat.index()].life, 20);
        }
        g.change_controller(g.object_ref(victim), Q);
        settle(&mut g);
        assert_eq!(
            g.object_view(victim).zone,
            if indestructible {
                Battlefield
            } else {
                Graveyard
            }
        );
        assert_eq!(g.state.players[P.index()].life, 20);
        assert_eq!(g.state.players[Q.index()].life, 20 - damage);
    }
}

#[test]
fn thoughtseize_reveals_every_card_but_the_caster_must_choose_a_nonland_before_losing_life() {
    let mut g = scenario(P);
    let spell = put(&mut g, P, "Thoughtseize", Hand);
    let land = put(&mut g, Q, "Island", Hand);
    let creature = put(&mut g, Q, "Hill Giant", Hand);
    let instant = put(&mut g, Q, "Shock", Hand);
    cast(&mut g, spell, Some(Target::Player(Q)));
    assert!(
        !g.observe(P)
            .objects
            .iter()
            .any(|o| [land, creature, instant].contains(&o.id))
    );
    passes(&mut g);
    assert_eq!(g.actor(), Some(P));
    assert_eq!(g.state.players[P.index()].life, 20);
    for id in [land, creature, instant] {
        assert!(g.observe(P).objects.iter().any(|o| o.id == id));
    }
    let object = g.object_ref(land);
    reject(&mut g, Action::ChooseRevealedDiscard { object });
    for chosen in [creature, instant] {
        let mut child = g.clone();
        let object = g.object_ref(chosen);
        branch(&mut child, Action::ChooseRevealedDiscard { object });
        settle(&mut child);
        assert_eq!(child.object_view(chosen).zone, Graveyard);
        assert_eq!(child.object_view(land).zone, Hand);
        assert_eq!(child.hand_count(Q), 2);
        assert_eq!(child.state.players[P.index()].life, 18);
        assert_eq!(child.state.players[Q.index()].life, 20);
    }
}

#[test]
fn thoughtseize_still_costs_two_life_for_an_empty_hand_or_an_all_land_self_target() {
    for seat in [P, Q] {
        let mut g = scenario(P);
        let spell = put(&mut g, P, "Thoughtseize", Hand);
        let land = put(&mut g, P, "Swamp", Hand);
        cast(&mut g, spell, Some(Target::Player(seat)));
        settle(&mut g);
        assert_eq!(g.object_view(land).zone, Hand);
        assert_eq!(g.state.players[P.index()].life, 18);
        assert_eq!(g.state.players[Q.index()].life, 20);
    }
}
