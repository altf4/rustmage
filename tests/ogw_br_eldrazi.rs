//! Colorless payments, live conditions and the Eldrazi cast and death triggers.
use crate::{
    iko::{aim, branch},
    ogw_br_cards::*,
    support::*,
};
use rustmage_core::{cards::*, engine::*};

fn mana(card: CardId) -> Action {
    Action::ActivateMana {
        card,
        ability: 0,
        production: C,
        payment: [0; 6],
        counter_payment: Counters::default(),
    }
}

#[test]
fn bearer_and_obligator_target_before_the_optional_payment_even_if_countered() {
    for (name, bearer, size) in [
        ("Bearer of Silence", true, (2, 1)),
        ("Eldrazi Obligator", false, (3, 1)),
    ] {
        let mut g = scenario(P);
        let own = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let victim = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        let spare = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
        g.state.objects[victim as usize].tapped = true;
        let spell = play(&mut g, name, None);
        assert_eq!(g.object_view(spell).colors, 0);
        reject(&mut g, aim_at(Target::Player(P)));
        let target = if bearer {
            Target::Player(Q)
        } else {
            Target::Card(victim)
        };
        if !bearer {
            assert!(g.legal_actions().contains(&aim_at(Target::Card(own))));
        }
        aim(&mut g, target);
        let mut declined = g.clone();
        passes(&mut declined);
        act(&mut declined, Action::DeclineResolutionMana);
        settle(&mut declined);
        assert_eq!(stats(&declined, spell), size);
        assert!(declined.keywords(spell).contains(if bearer {
            Keywords::FLYING.union(Keywords::CANT_BLOCK)
        } else {
            Keywords::HASTE
        }));
        assert!(declined.on_battlefield(victim) && declined.object_view(victim).tapped);
        assert_eq!(declined.object_view(victim).controller, Q);

        act(&mut g, Action::Pass);
        let counter = put(&mut g, Q, "Essence Scatter", Zone::Hand);
        cast(&mut g, counter, Some(Target::Spell(spell)));
        passes(&mut g);
        assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
        g.state.players[0].mana = [0, 0, 2, 0, 0, 1];
        passes(&mut g);
        reject(
            &mut g,
            Action::PayResolutionMana {
                payment: [0, 0, 2, 0, 0, 0],
            },
        );
        branch(
            &mut g,
            Action::PayResolutionMana {
                payment: [0, 0, 1, 0, 0, 1],
            },
        );
        if bearer {
            assert_eq!(g.actor(), Some(Q));
            let wrong = g.object_ref(own);
            reject(&mut g, Action::Sacrifice { object: wrong });
            let object = g.object_ref(victim);
            act(&mut g, Action::Sacrifice { object });
        }
        settle(&mut g);
        assert_eq!(g.state.players[0].mana, [0, 0, 1, 0, 0, 0]);
        assert!(g.on_battlefield(spare));
        if bearer {
            assert_eq!(g.object_view(victim).zone, Zone::Graveyard);
        } else {
            assert_eq!(g.object_view(victim).controller, P);
            assert!(!g.object_view(victim).tapped);
            assert!(g.keywords(victim).contains(Keywords::HASTE));
            g.finish_cleanup();
            assert_eq!(g.object_view(victim).controller, Q);
            assert!(!g.keywords(victim).contains(Keywords::HASTE));
        }
    }
}

#[test]
fn defiler_exiles_own_creature_as_cost_and_uses_last_graveyard_power() {
    for (name, power) in [
        ("Souls of the Lost", 2),
        ("Aegis Turtle", 0),
        ("Hill Giant", 3),
    ] {
        let mut g = scenario(P);
        let source = enter(&mut g, "Dread Defiler");
        assert_eq!(stats(&g, source), (6, 8));
        let enemy = put(&mut g, Q, "Colossal Dreadmaw", Zone::Graveyard);
        let land = put(&mut g, P, "Island", Zone::Graveyard);
        reject(&mut g, activation(source, 0));
        let donor = put(&mut g, P, name, Zone::Graveyard);
        assert_eq!(stats(&g, donor).0, power);
        g.state.players[0].mana = [0, 0, 4, 0, 0, 0];
        reject(&mut g, activation(source, 0));
        g.state.players[0].mana = [0, 0, 3, 0, 0, 1];
        act(&mut g, activation(source, 0));
        reject(&mut g, aim_at(Target::Player(P)));
        aim(&mut g, Target::Player(Q));
        for card in [enemy, land] {
            let invalid = cost(&g, card);
            reject(&mut g, invalid);
        }
        let exile = cost(&g, donor);
        branch(&mut g, exile);
        finish_payment(&mut g);
        assert_eq!(g.object_view(donor).zone, Zone::Exile);
        assert_eq!(g.state.players[0].mana, [0; 6]);
        if name == "Hill Giant" {
            g.move_object(donor, Zone::Hand);
        }
        if name == "Souls of the Lost" {
            assert_eq!(stats(&g, donor).0, 1);
        }
        settle(&mut g);
        assert_eq!(g.state.players[1].life, 20 - power);
        assert_eq!(g.state.players[1].damage_received_this_turn, 0);
    }
}

#[test]
fn translator_pays_life_once_per_copy_and_funds_repeated_essence_depletion() {
    let mut g = scenario(P);
    let translator = enter(&mut g, "Kozilek's Translator");
    let depleter = enter(&mut g, "Essence Depleter");
    assert_eq!(stats(&g, translator), (3, 5));
    assert_eq!(stats(&g, depleter), (2, 3));
    g.state.players[0].mana = [0; 6];
    reject(&mut g, activation(depleter, 0));
    let second = ogw(&mut g, P, "Kozilek's Translator", Zone::Battlefield);
    g.state.objects[second as usize].tapped = true;
    branch(&mut g, mana(translator));
    assert_eq!(g.state.players[0].life, 19);
    assert_eq!(g.state.players[0].mana, C);
    assert!(g.state.stack.is_empty() && !g.object_view(translator).tapped);
    reject(&mut g, mana(translator));
    act(&mut g, activation(depleter, 0));
    reject(&mut g, aim_at(Target::Player(P)));
    aim(&mut g, Target::Player(Q));
    act(&mut g, mana(second));
    pay(&mut g);
    assert_eq!(g.state.players[0].life, 18);
    settle(&mut g);
    assert_eq!((g.state.players[0].life, g.state.players[1].life), (19, 19));
    reject(&mut g, mana(second));
    g.state.players[0].mana = [0, 0, 1, 0, 0, 1];
    act(&mut g, activation(depleter, 0));
    aim(&mut g, Target::Player(Q));
    pay(&mut g);
    settle(&mut g);
    assert_eq!((g.state.players[0].life, g.state.players[1].life), (20, 18));
    assert!(!g.object_view(depleter).tapped);
    g.begin_turn();
    act(&mut g, mana(translator));
    assert_eq!(g.state.players[0].life, 19);
    put(&mut g, Q, "Leyline of Sanctity", Zone::Battlefield);
    g.state.players[0].mana = [0, 0, 1, 0, 0, 1];
    reject(&mut g, activation(depleter, 0));
}

#[test]
fn pumps_stack_on_the_same_incarnation_and_expire_or_kill_at_zero_toughness() {
    for (name, initial, once, twice, generic) in [
        ("Havoc Sower", (3, 3), (5, 4), (7, 5), 1),
        ("Maw of Kozilek", (2, 5), (4, 3), (6, 1), 0),
        ("Kozilek's Shrieker", (3, 2), (4, 2), (5, 2), 0),
    ] {
        let mut g = scenario(P);
        let id = enter(&mut g, name);
        assert_eq!(stats(&g, id), initial);
        assert!(!g.keywords(id).contains(Keywords::MENACE));
        for expected in [once, twice] {
            g.state.players[0].mana = [0, 0, 2, 0, 0, 0];
            reject(&mut g, activation(id, 0));
            g.state.players[0].mana = [0, 0, generic, 0, 0, 1];
            act(&mut g, activation(id, 0));
            pay(&mut g);
            assert_eq!(g.state.players[0].mana, [0; 6]);
            settle(&mut g);
            assert_eq!(stats(&g, id), expected, "{name}");
            assert_eq!(
                g.keywords(id).contains(Keywords::MENACE),
                name == "Kozilek's Shrieker"
            );
        }
        let mut reset = g.clone();
        reset.finish_cleanup();
        assert_eq!(stats(&reset, id), initial);
        assert!(!reset.keywords(id).contains(Keywords::MENACE));
        g.state.players[0].mana = [0, 0, generic, 0, 0, 1];
        act(&mut g, activation(id, 0));
        pay(&mut g);
        if name == "Maw of Kozilek" {
            settle(&mut g);
            assert_eq!(g.object_view(id).zone, Zone::Graveyard);
        } else {
            g.move_object(id, Zone::Exile);
            g.move_object(id, Zone::Battlefield);
            settle(&mut g);
            assert_eq!(stats(&g, id), initial);
            assert!(!g.keywords(id).contains(Keywords::MENACE));
        }
    }
}

#[test]
fn immobilizer_checks_late_blockers_and_slaughter_drone_kills_a_larger_creature() {
    let mut g = scenario(P);
    let attacker = ogw(&mut g, P, "Slaughter Drone", Zone::Battlefield);
    let source = enter(&mut g, "Immobilizer Eldrazi");
    assert_eq!(stats(&g, attacker), (2, 2));
    assert_eq!(stats(&g, source), (2, 1));
    g.state.players[0].mana = [0, 0, 3, 0, 0, 0];
    reject(&mut g, activation(source, 0));
    reject(&mut g, activation(attacker, 0));
    g.state.players[0].mana = [0, 0, 2, 0, 0, 2];
    act(&mut g, activation(source, 0));
    act(
        &mut g,
        Action::PayCosts {
            payment: [0, 0, 2, 0, 0, 1],
        },
    );
    settle(&mut g);
    g.move_object(source, Zone::Graveyard);
    act(&mut g, activation(attacker, 0));
    pay(&mut g);
    settle(&mut g);
    assert!(g.keywords(attacker).contains(Keywords::DEATHTOUCH));
    let mut clean = g.clone();
    clean.finish_cleanup();
    assert!(!clean.keywords(attacker).contains(Keywords::DEATHTOUCH));
    let tough = put(&mut g, Q, "Aegis Turtle", Zone::Battlefield);
    let equal = put(&mut g, Q, "Colossal Dreadmaw", Zone::Battlefield);
    blockers(&mut g, attacker);
    reject(
        &mut g,
        Action::Block {
            attacker,
            blocker: tough,
        },
    );
    act(
        &mut g,
        Action::Block {
            attacker,
            blocker: equal,
        },
    );
    act(&mut g, Action::FinishBlockers);
    passes(&mut g);
    assert_eq!(g.object_view(equal).zone, Zone::Graveyard);
    assert_eq!(g.object_view(attacker).zone, Zone::Graveyard);
}

#[test]
fn another_colorless_creature_controls_haste_live_and_life_loss_only_at_resolution() {
    let mut g = scenario(P);
    put(&mut g, P, "Manalith", Zone::Battlefield);
    put(&mut g, Q, "Ornithopter", Zone::Battlefield);
    let aggressor = enter(&mut g, "Eldrazi Aggressor");
    assert_eq!(stats(&g, aggressor), (2, 3));
    assert!(!g.keywords(aggressor).contains(Keywords::HASTE));
    let reaver = enter(&mut g, "Reaver Drone");
    assert_eq!(stats(&g, reaver), (2, 1));
    assert!(g.keywords(aggressor).contains(Keywords::HASTE));
    let mut alone = g.clone();
    alone.move_object(reaver, Zone::Graveyard);
    alone.begin_step(Step::BeginCombat);
    passes(&mut alone);
    reject(&mut alone, Action::Attack { card: aggressor });
    g.begin_step(Step::Upkeep);
    g.prepare_triggers();
    assert_eq!(g.state.stack.len(), 1);
    let mut together = g.clone();
    settle(&mut together);
    assert_eq!(together.state.players[0].life, 20);
    g.move_object(aggressor, Zone::Exile);
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 19);
    g.begin_step(Step::Upkeep);
    g.prepare_triggers();
    put(&mut g, P, "Ornithopter", Zone::Battlefield);
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 19);
}

#[test]
fn sky_scourer_counts_colorless_casts_including_a_countered_black_cost_spell() {
    let mut g = scenario(P);
    let sky = enter(&mut g, "Sky Scourer");
    assert_eq!(stats(&g, sky), (1, 2));
    assert!(g.keywords(sky).contains(Keywords::FLYING));
    enter(&mut g, "Grizzly Bears");
    assert_eq!(stats(&g, sky), (1, 2));
    enter(&mut g, "Ornithopter");
    assert_eq!(stats(&g, sky), (2, 2));
    let drone = play(&mut g, "Slaughter Drone", None);
    act(&mut g, Action::Pass);
    let counter = put(&mut g, Q, "Essence Scatter", Zone::Hand);
    cast(&mut g, counter, Some(Target::Spell(drone)));
    settle(&mut g);
    assert_eq!(g.object_view(drone).zone, Zone::Graveyard);
    assert_eq!(stats(&g, sky), (3, 2));
    g.finish_cleanup();
    assert_eq!(stats(&g, sky), (1, 2));
}

#[test]
fn sifter_sees_each_other_nontoken_in_a_sweep_and_the_scions_can_pay_immediately() {
    let mut g = scenario(P);
    let sifter = enter(&mut g, "Sifter of Skulls");
    assert_eq!(stats(&g, sifter), (4, 3));
    put(&mut g, P, "Bear Cub", Zone::Battlefield);
    put(&mut g, P, "Hill Giant", Zone::Battlefield);
    put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    g.create_tokens(P, Card::from_catalogue_id(5258), 1, false);
    let wipe = put(&mut g, P, "Day of Judgment", Zone::Hand);
    cast(&mut g, wipe, None);
    passes(&mut g);
    for _ in 0..2 {
        if matches!(g.state.pending, Pending::OrderTriggers { .. }) {
            choose(&mut g, |a| matches!(a, Action::PutTrigger { .. }));
        }
    }
    assert_eq!(g.object_view(sifter).zone, Zone::Graveyard);
    assert_eq!(g.state.stack.len(), 2);
    settle(&mut g);
    let tokens: Vec<_> = g.controlled_token_ids(P).collect();
    assert_eq!(tokens.len(), 2);
    g.state.players[0].mana = [0; 6];
    for id in tokens {
        assert_eq!(stats(&g, id), (1, 1));
        assert_eq!(g.object_view(id).colors, 0);
        assert!(g.has_subtype(id, "Scion") && g.has_subtype(id, "Eldrazi"));
        act(&mut g, mana(id));
        assert!(!g.on_battlefield(id));
    }
    assert_eq!(g.state.players[0].mana, [0, 0, 0, 0, 0, 2]);
}

#[test]
fn inverter_replaces_only_its_controllers_library_and_neither_player_sees_the_exiles() {
    for empty in [false, true] {
        let mut g = scenario(Q);
        let other = g.state.players[0].library.clone();
        let enemy = put(&mut g, P, "Mountain", Zone::Graveyard);
        let mut grave = Vec::new();
        if !empty {
            for name in ["Island", "Shock", "Bear Cub"] {
                grave.push(put(&mut g, Q, name, Zone::Graveyard));
            }
        }
        put(&mut g, Q, "Swamp", Zone::Library);
        let old = g.state.players[1].library.clone();
        let source = ogw(&mut g, Q, "Inverter of Truth", Zone::Hand);
        cast(&mut g, source, None);
        passes(&mut g);
        assert_eq!(stats(&g, source), (6, 6));
        assert!(g.keywords(source).contains(Keywords::FLYING));
        g.move_object(source, Zone::Hand);
        act(&mut g, Action::Pass);
        branch(&mut g, Action::Pass);
        assert!(g.outcome().is_none());
        let mut library = g.state.players[1].library.to_vec();
        library.sort_unstable();
        assert_eq!(library, grave);
        assert_eq!(g.state.players[0].library, other);
        assert_eq!(g.object_view(enemy).zone, Zone::Graveyard);
        for p in [P, Q] {
            let view = g.observe(p);
            for &id in old.iter() {
                assert_eq!(g.object_view(id).zone, Zone::Exile);
                assert!(g.exiled_face_down(g.object_ref(id)));
                assert!(!g.can_view_hideaway(p, g.object_ref(id)));
                assert!(view.objects.iter().all(|o| o.id != id));
            }
        }
    }
}
