//! Heroic uses the caster, the targeted incarnation and the creatures present at resolution.
use crate::{
    flows::{advance, attack, resolve},
    forks::{aim, branch},
    passes,
    support::*,
    ths_white_blue_devotion_cards::{scry_one, target},
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Exile, Hand, Library};
use rustmage_core::{cards::*, engine::*};

fn jump(g: &mut Game, id: CardId) {
    let spell = put(g, P, "Jump", Hand);
    cast(g, spell, Some(Target::Card(id)));
}

#[test]
fn onslaught_allows_zero_one_or_two_distinct_creatures_and_pumps_only_survivors() {
    for count in 0..=2 {
        let mut g = scenario(P);
        let ids = [P, Q, P].map(|p| put(&mut g, p, "Bear Cub", Battlefield));
        let card = put(&mut g, P, "Dauntless Onslaught", Hand);
        g.state.players[0].mana = [1, 0, 0, 0, 0, 2];
        act(&mut g, Action::AnnounceCast { card });
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Player(P),
            },
        );
        for &id in &ids[..count] {
            branch(&mut g, target(id));
            reject(&mut g, target(id));
        }
        if count == 2 {
            reject(&mut g, target(ids[2]));
        }
        if g.legal_actions().contains(&Action::FinishTargets) {
            act(&mut g, Action::FinishTargets);
        }
        pay(&mut g);
        assert_eq!(g.state.players[0].mana, [0; 6]);
        for blink in [false, true] {
            let mut trial = g.clone();
            if blink {
                trial.move_object(ids[0], Exile);
                trial.move_object(ids[0], Battlefield);
            }
            settle(&mut trial);
            for (index, id) in ids.into_iter().enumerate() {
                let affected = index < count && (!blink || index != 0);
                assert_eq!(stats(&trial, id), if affected { (4, 4) } else { (2, 2) });
            }
            trial.finish_cleanup();
            for id in ids {
                assert_eq!(stats(&trial, id), (2, 2));
            }
        }
    }
}

#[test]
fn one_onslaught_orders_both_heroic_triggers_before_its_temporary_bonus() {
    let mut g = scenario(P);
    let hero = put(&mut g, P, "Fabled Hero", Battlefield);
    let leader = put(&mut g, P, "Phalanx Leader", Battlefield);
    let outsider = put(&mut g, Q, "Bear Cub", Battlefield);
    let joining = put(&mut g, Q, "Bear Cub", Battlefield);
    assert_eq!(stats(&g, hero), (2, 2));
    assert_eq!(stats(&g, leader), (1, 1));
    assert!(g.keywords(hero).contains(Keywords::DOUBLE_STRIKE));
    let spell = put(&mut g, P, "Dauntless Onslaught", Hand);
    announce(&mut g, spell, &[Target::Card(hero), Target::Card(leader)]);
    let orders: Vec<_> = g
        .legal_actions()
        .into_iter()
        .filter(|a| matches!(a, Action::PutTrigger { .. }))
        .collect();
    assert_eq!(orders.len(), 2);
    for choice in orders {
        let mut trial = g.clone();
        branch(&mut trial, choice);
        trial.change_controller(trial.object_ref(joining), P);
        advance(&mut trial, |g| {
            g.state.pending == Pending::Priority && g.state.stack.len() == 1
        });
        assert_eq!(trial.counter_count(hero, CounterKind::PlusOne), 2);
        assert_eq!(trial.counter_count(leader, CounterKind::PlusOne), 1);
        assert_eq!(stats(&trial, hero), (4, 4));
        assert_eq!(stats(&trial, leader), (2, 2));
        assert_eq!(stats(&trial, joining), (3, 3));
        assert_eq!(stats(&trial, outsider), (2, 2));
        settle(&mut trial);
        assert_eq!(stats(&trial, hero), (6, 6));
        assert_eq!(stats(&trial, leader), (4, 4));
        trial.finish_cleanup();
        assert_eq!(stats(&trial, hero), (4, 4));
        assert_eq!(stats(&trial, leader), (2, 2));
    }
}

#[test]
fn fabled_hero_triggers_on_bestow_then_hits_in_both_damage_steps() {
    let mut g = scenario(P);
    let hero = put(&mut g, P, "Fabled Hero", Battlefield);
    let shieldmate = put(&mut g, P, "Nyxborn Shieldmate", Hand);
    let object = g.object_ref(shieldmate);
    act(
        &mut g,
        Action::AnnouncePrintedManaAlternative {
            object,
            face: CastFace::Bestow,
            cost: ManaCost::with_symbols(2, &[ChoiceColor::White]),
            flash_surcharge: false,
            origin: PaidCastOrigin::Ordinary,
        },
    );
    aim(&mut g, Target::Card(hero));
    pay(&mut g);
    passes(&mut g);
    assert_eq!(stats(&g, hero), (3, 3));
    settle(&mut g);
    assert_eq!(stats(&g, hero), (4, 5));
    attack(&mut g, hero);
    advance(&mut g, |g| g.state.players[1].life == 16);
    advance(&mut g, |g| g.state.players[1].life == 12);
}

#[test]
fn favored_hoplite_prevents_its_own_shock_and_later_combat_but_only_this_turn() {
    let mut g = scenario(P);
    let hero = put(&mut g, P, "Favored Hoplite", Battlefield);
    assert_eq!(stats(&g, hero), (1, 2));
    let enemy = put(&mut g, Q, "Hill Giant", Battlefield);
    let shock = put(&mut g, P, "Shock", Hand);
    cast(&mut g, shock, Some(Target::Card(hero)));
    assert_eq!(g.state.stack.len(), 2);
    passes(&mut g);
    assert_eq!(g.counter_count(hero, CounterKind::PlusOne), 1);
    settle(&mut g);
    assert_eq!(g.object_view(hero).damage, 0);
    let event = DamageEvent {
        source: g.damage_source(enemy),
        target: Target::Card(hero),
        amount: 2,
        combat: true,
        preventable: true,
    };
    g.apply_damage_batch(&[event]);
    g.advance_replacements(true);
    assert_eq!(g.object_view(hero).damage, 0);
    g.apply_damage_batch(&[DamageEvent {
        preventable: false,
        ..event
    }]);
    g.advance_replacements(true);
    assert_eq!(g.object_view(hero).damage, 2);
    g.finish_cleanup();
    g.apply_damage_batch(&[event]);
    g.advance_replacements(true);
    assert_eq!(g.object_view(hero).damage, 2);

    let mut g = scenario(Q);
    let hero = put(&mut g, P, "Favored Hoplite", Battlefield);
    let shock = put(&mut g, Q, "Shock", Hand);
    cast(&mut g, shock, Some(Target::Card(hero)));
    assert_eq!(g.state.stack.len(), 1);
    settle(&mut g);
    assert_eq!(g.object_view(hero).zone, Zone::Graveyard);
}

#[test]
fn phalanx_leader_counts_tokens_and_each_counter_replacement_independently() {
    let mut g = scenario(P);
    let leader = put(&mut g, P, "Phalanx Leader", Battlefield);
    put(&mut g, P, "Hardened Scales", Battlefield);
    let maker = put(&mut g, P, "Evangel of Heliod", Hand);
    cast(&mut g, maker, None);
    settle(&mut g);
    assert_eq!(g.controlled_token_ids(P).count(), 4);
    jump(&mut g, leader);
    resolve(&mut g);
    for id in [leader, maker].into_iter().chain(g.controlled_token_ids(P)) {
        assert_eq!(g.counter_count(id, CounterKind::PlusOne), 2);
    }
}

#[test]
fn anax_and_cymede_give_the_resolving_team_trample_and_a_temporary_bonus() {
    let mut g = scenario(P);
    let leaders = put(&mut g, P, "Anax and Cymede", Battlefield);
    let bear = put(&mut g, P, "Bear Cub", Battlefield);
    let enemy = put(&mut g, Q, "Bear Cub", Battlefield);
    assert_eq!(stats(&g, leaders), (3, 2));
    assert!(
        g.keywords(leaders)
            .contains(Keywords::FIRST_STRIKE.union(Keywords::VIGILANCE))
    );
    jump(&mut g, leaders);
    let arriving = put(&mut g, P, "Bear Cub", Battlefield);
    passes(&mut g);
    let later = put(&mut g, P, "Bear Cub", Battlefield);
    assert_eq!(stats(&g, leaders), (4, 3));
    assert!(g.keywords(leaders).contains(Keywords::TRAMPLE));
    for id in [bear, arriving] {
        assert_eq!(stats(&g, id), (3, 3));
        assert!(g.keywords(id).contains(Keywords::TRAMPLE));
    }
    for id in [enemy, later] {
        assert_eq!(stats(&g, id), (2, 2));
        assert!(!g.keywords(id).contains(Keywords::TRAMPLE));
    }
    settle(&mut g);
    attack(&mut g, leaders);
    assert!(!g.object_view(leaders).tapped);
    g.finish_cleanup();
    assert_eq!(stats(&g, leaders), (3, 2));
    for id in [leaders, bear, arriving] {
        assert!(!g.keywords(id).contains(Keywords::TRAMPLE));
    }
}

#[test]
fn battlewise_puts_its_counter_before_private_scry_even_if_the_targeting_spell_fails() {
    let mut g = scenario(P);
    let hero = put(&mut g, P, "Battlewise Hoplite", Battlefield);
    put(&mut g, P, "Shock", Library);
    assert_eq!(stats(&g, hero), (2, 2));
    jump(&mut g, hero);
    for departed in [false, true] {
        let mut trial = g.clone();
        if departed {
            trial.move_object(hero, Exile);
            trial.move_object(hero, Battlefield);
        }
        passes(&mut trial);
        assert_eq!(
            trial.counter_count(hero, CounterKind::PlusOne),
            u64::from(!departed)
        );
        scry_one(&mut trial, P);
        settle(&mut trial);
        assert_eq!(trial.keywords(hero).contains(Keywords::FLYING), !departed);
    }
}

#[test]
fn fortune_hunter_draws_privately_before_its_spell_and_ignores_retargeted_copies() {
    let mut g = scenario(P);
    let hero = put(&mut g, P, "Triton Fortune Hunter", Battlefield);
    let draw = put(&mut g, P, "Shock", Library);
    assert_eq!(stats(&g, hero), (2, 2));
    jump(&mut g, hero);
    act(&mut g, Action::Pass);
    branch(&mut g, Action::Pass);
    assert_eq!(g.object_view(draw).zone, Hand);
    assert!(!g.observe(Q).known_hand.contains(&g.object_ref(draw)));
    assert!(!g.keywords(hero).contains(Keywords::FLYING));
    settle(&mut g);
    assert!(g.keywords(hero).contains(Keywords::FLYING));
    let bear = put(&mut g, Q, "Bear Cub", Battlefield);
    let growth = put(&mut g, P, "Giant Growth", Hand);
    let reversal = put(&mut g, P, "Narset's Reversal", Hand);
    cast(&mut g, growth, Some(Target::Card(bear)));
    cast(&mut g, reversal, Some(Target::Spell(growth)));
    passes(&mut g);
    branch(
        &mut g,
        Action::SetStackTarget {
            index: 0,
            target: Target::Card(hero),
        },
    );
    if g.legal_actions().contains(&Action::FinishStackTargets) {
        act(&mut g, Action::FinishStackTargets);
    }
    assert_eq!(g.state.stack.len(), 1);
    assert!(g.state.stack[0].is_copy);
    settle(&mut g);
    assert_eq!(stats(&g, hero), (5, 5));
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
}

#[test]
fn artisan_can_decline_copy_its_own_incarnation_or_copy_twice_without_entering() {
    let mut g = scenario(P);
    let artisan = put(&mut g, P, "Artisan of Forms", Battlefield);
    let exact = g.object_ref(artisan);
    let elf = put(&mut g, Q, "Elvish Visionary", Battlefield);
    let land = put(&mut g, Q, "Island", Battlefield);
    assert_eq!(stats(&g, artisan), (1, 1));
    g.add_counter(artisan, CounterKind::PlusOne, 1);
    jump(&mut g, artisan);
    reject(&mut g, target(land));
    let mut self_copy = g.clone();
    aim(&mut self_copy, Target::Card(artisan));
    passes(&mut self_copy);
    branch(&mut self_copy, Action::ChooseOptional { accept: true });
    settle(&mut self_copy);
    assert_eq!(
        self_copy.object_view(artisan).card,
        Card::from_name("Artisan of Forms").unwrap()
    );
    // Copying itself retains a second instance alongside the printed one.
    // The triggers choose independent targets and resolve in reverse order.
    jump(&mut self_copy, artisan);
    let choices: Vec<_> = self_copy
        .legal_actions()
        .into_iter()
        .filter(|action| matches!(action, Action::PutTrigger { .. }))
        .collect();
    assert_eq!(choices.len(), 2);
    assert_ne!(choices[0], choices[1]);
    for choice in choices {
        let mut trial = self_copy.clone();
        branch(&mut trial, choice);
        aim(&mut trial, Target::Card(elf));
        aim(&mut trial, Target::Card(artisan));
        assert_eq!(trial.state.stack.len(), 3);
        assert_ne!(trial.state.stack[1].id, trial.state.stack[2].id);
        for retained in [2, 1] {
            passes(&mut trial);
            branch(&mut trial, Action::ChooseOptional { accept: true });
            assert_eq!(
                trial
                    .object_view(artisan)
                    .copied_triggers
                    .unwrap()
                    .templates()
                    .len(),
                retained
            );
        }
        settle(&mut trial);
        assert_eq!(trial.object_ref(artisan), exact);
        assert_eq!(trial.object_view(artisan).card, trial.object_view(elf).card);
        assert_eq!(trial.state.players[0].cards_drawn_this_turn, 0);
        assert_eq!(stats(&trial, artisan), (2, 2));
    }

    aim(&mut g, Target::Card(elf));
    let mut stale = g.clone();
    stale.move_object(elf, Exile);
    stale.move_object(elf, Battlefield);
    settle(&mut stale);
    assert_eq!(
        stale.object_view(artisan).card,
        Card::from_name("Artisan of Forms").unwrap()
    );
    passes(&mut g);
    let mut decline = g.clone();
    branch(&mut decline, Action::ChooseOptional { accept: false });
    assert!(decline.object_view(artisan).has_subtype("Wizard"));
    branch(&mut g, Action::ChooseOptional { accept: true });
    settle(&mut g);
    assert_eq!(g.object_ref(artisan), exact);
    assert_eq!(g.object_view(artisan).card, g.object_view(elf).card);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 0);
    assert_eq!(stats(&g, artisan), (2, 2));
    let maker = put(&mut g, P, "Evangel of Heliod", Hand);
    cast(&mut g, maker, None);
    settle(&mut g);
    let soldier = g.controlled_token_ids(P).next().unwrap();
    jump(&mut g, artisan);
    aim(&mut g, Target::Card(soldier));
    passes(&mut g);
    branch(&mut g, Action::ChooseOptional { accept: true });
    settle(&mut g);
    assert_eq!(g.object_ref(artisan), exact);
    assert!(g.object_view(artisan).has_subtype("Soldier"));
    assert!(!g.object_view(artisan).is_token());
    assert_eq!(
        g.object_view(artisan)
            .copied_triggers
            .unwrap()
            .templates()
            .len(),
        1
    );
    assert_eq!(g.counter_count(artisan, CounterKind::PlusOne), 1);
    assert_eq!(stats(&g, artisan), (2, 2));
}

#[test]
fn horizon_chimera_flashes_in_before_two_draws_and_gains_only_for_actual_own_draws() {
    let mut g = scenario(P);
    let draw = put(&mut g, P, "Divination", Hand);
    let chimera = put(&mut g, P, "Horizon Chimera", Hand);
    cast(&mut g, draw, None);
    g.state.players[0].mana = [0, 1, 0, 0, 1, 2];
    cast(&mut g, chimera, None);
    passes(&mut g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    assert_eq!(stats(&g, chimera), (3, 2));
    assert!(
        g.keywords(chimera)
            .contains(Keywords::FLYING.union(Keywords::TRAMPLE))
    );
    passes(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 2);
    assert_eq!(g.state.players[0].life, 20);
    advance(&mut g, |g| g.state.players[0].life == 21);
    assert_eq!(g.state.stack.len(), 1);
    resolve(&mut g);
    assert_eq!(g.state.players[0].life, 22);
    g.draw(Q);
    resolve(&mut g);
    assert_eq!(g.state.players[0].life, 22);

    put(&mut g, P, "Underrealm Lich", Battlefield);
    let chosen = put(&mut g, P, "Island", Library);
    let spell = put(&mut g, P, "Warlord's Fury", Hand);
    g.state.players[0].mana = [0, 0, 0, 1, 0, 0];
    cast(&mut g, spell, None);
    passes(&mut g);
    assert!(g.observe(Q).library_selection.is_none());
    branch(&mut g, Action::SelectLibrary { card: chosen });
    settle(&mut g);
    assert_eq!(g.object_view(chosen).zone, Hand);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 2);
    assert_eq!(g.state.players[0].life, 22);
}
