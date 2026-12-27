//! Played combat and tribal interactions from the Rivals blue and gold cards.
use crate::{
    rix_cards_blue_gold::{O, P, declare, reach, step, target},
    support::*,
};
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

pub(super) fn activate(game: &mut Game, source: CardId, ability: u16, target: Option<Target>) {
    choose(game, |a| {
        matches!(a, Action::Activate { card, ability: index, target: actual, .. }
        if *card == source && *index == ability && *actual == target)
            || matches!(a, Action::AnnounceActivate { card, ability: index, .. }
            if *card == source && *index == ability)
    });
    if game.state.announcing.is_some() {
        if let Some(target) = target {
            act(game, Action::ChooseTarget { target });
        }
        while game.state.announcing.is_some() {
            choose(game, |a| {
                matches!(
                    a,
                    Action::FinishTargets
                        | Action::PayCosts { .. }
                        | Action::ChooseActivationCost { .. }
                )
            });
        }
    }
}

pub(super) fn finish_unblocked(game: &mut Game) {
    reach(game, |game| {
        game.legal_actions().contains(&Action::FinishBlockers)
    });
    act(game, Action::FinishBlockers);
    reach(game, |game| {
        matches!(game.state.step, Step::CombatDamage | Step::EndCombat)
            && game.state.pending == Pending::Priority
    });
}

#[test]
fn merfolk_counts_tap_exact_bodies_and_token_hexproof_is_live() {
    let mut game = scenario(P);
    let incursion = put(&mut game, P, "Aquatic Incursion", Zone::Hand);
    let kumena = put(&mut game, P, "Kumena, Tyrant of Orazca", Zone::Battlefield);
    let own = put(&mut game, P, "Sworn Guardian", Zone::Battlefield);
    let foreign = put(&mut game, O, "Sworn Guardian", Zone::Battlefield);
    let extra = put(&mut game, P, "Mist-Cloaked Herald", Zone::Battlefield);
    cast(&mut game, incursion, None);
    settle(&mut game);
    let tokens: Vec<_> = game
        .observe(P)
        .objects
        .into_iter()
        .filter(|row| row.is_token() && row.zone == Zone::Battlefield)
        .map(|row| {
            assert_eq!(row.card, Card::from_catalogue_id(5576));
            assert!(row.keywords.contains(Keywords::HEXPROOF));
            row.id
        })
        .collect();
    assert_eq!(tokens.len(), 2);
    activate(&mut game, incursion, 0, Some(Target::Card(foreign)));
    settle(&mut game);
    let mut blocked = game.clone();
    let decoy = put(&mut blocked, O, "Grizzly Bears", Zone::Battlefield);
    blocked.state.active = O;
    blocked.state.priority = O;
    declare(&mut blocked, &[foreign, decoy]);
    reach(&mut blocked, |game| game.state.pending == Pending::Blockers);
    reject(
        &mut blocked,
        Action::Block {
            blocker: own,
            attacker: foreign,
        },
    );
    act(
        &mut blocked,
        Action::Block {
            blocker: own,
            attacker: decoy,
        },
    );

    let mut five = game.clone();
    choose(
        &mut five,
        |a| matches!(a, Action::AnnounceActivate { card, ability: 2, .. } if *card == kumena),
    );
    tap_cost(&mut five, &[kumena, own, extra, tokens[0], tokens[1]]);
    settle(&mut five);
    assert_eq!(five.counter_count(foreign, CounterKind::PlusOne), 0);
    for card in [kumena, own, extra, tokens[0], tokens[1]] {
        assert_eq!(five.counter_count(card, CounterKind::PlusOne), 1);
    }

    let mut one = game.clone();
    choose(
        &mut one,
        |a| matches!(a, Action::AnnounceActivate { card, ability: 0, .. } if *card == kumena),
    );
    tap_cost(&mut one, &[own]);
    settle(&mut one);
    assert!(!one.object_view(kumena).tapped);
    let decoy = put(&mut one, P, "Grizzly Bears", Zone::Battlefield);
    declare(&mut one, &[kumena, decoy]);
    reach(&mut one, |game| game.state.pending == Pending::Blockers);
    reject(
        &mut one,
        Action::Block {
            blocker: foreign,
            attacker: kumena,
        },
    );
    act(
        &mut one,
        Action::Block {
            blocker: foreign,
            attacker: decoy,
        },
    );

    choose(
        &mut game,
        |a| matches!(a, Action::AnnounceActivate { card, ability: 1, .. } if *card == kumena),
    );
    tap_cost(&mut game, &[kumena, own, tokens[0]]);
    assert!(game.object_view(kumena).tapped);
    assert!(game.object_view(tokens[0]).tapped);
    settle(&mut game);
    assert_eq!(game.observe(P).players[P.index()].hand_count, 1);
}

fn tap_cost(game: &mut Game, cards: &[CardId]) {
    for _ in 0..16 {
        if game.state.announcing.is_none() {
            return;
        }
        choose(game, |a| match a {
            Action::ChooseAdditionalCost { object } => cards.contains(&object.card),
            Action::BeginOrderedCosts
            | Action::FinishAdditionalCostGroup
            | Action::PayCosts { .. } => true,
            _ => false,
        });
    }
    panic!("tap payment did not commit");
}

#[test]
fn seer_and_creeper_preserve_exact_recovery_and_mana() {
    let mut game = scenario(P);
    let seer = put(&mut game, P, "Atzocan Seer", Zone::Battlefield);
    let own = put(&mut game, P, "Colossal Dreadmaw", Zone::Graveyard);
    let foreign = put(&mut game, O, "Colossal Dreadmaw", Zone::Graveyard);
    let creeper = put(&mut game, P, "Jungle Creeper", Zone::Graveyard);
    let old = game.observe(P).players[P.index()].mana[1];
    choose(
        &mut game,
        |a| matches!(a, Action::ActivateMana { card, production, .. } if *card == seer && production[1] == 1),
    );
    assert_eq!(game.observe(P).players[P.index()].mana[1], old + 1);
    assert!(game.object_view(seer).tapped);
    activate(&mut game, seer, 1, Some(Target::Card(own)));
    assert_eq!(game.object_view(seer).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(own).zone, Zone::Hand);
    assert_eq!(game.object_view(foreign).zone, Zone::Graveyard);

    activate(&mut game, creeper, 0, None);
    let mut stale = game.clone();
    stale.move_object(creeper, Zone::Exile);
    stale.move_object(creeper, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.object_view(creeper).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(creeper).zone, Zone::Hand);
}

#[test]
fn aura_bearer_controls_optional_draw_and_live_pirate_stats() {
    let mut game = scenario(P);
    let obsession = put(&mut game, P, "Curious Obsession", Zone::Hand);
    let pirate = put(&mut game, O, "Kitesail Corsair", Zone::Battlefield);
    let bear = put(&mut game, O, "Grizzly Bears", Zone::Battlefield);
    let pirate_legs = put(&mut game, P, "Sea Legs", Zone::Hand);
    let bear_legs = put(&mut game, P, "Sea Legs", Zone::Hand);
    cast(&mut game, obsession, Some(Target::Card(pirate)));
    settle(&mut game);
    cast(&mut game, pirate_legs, Some(Target::Card(pirate)));
    settle(&mut game);
    cast(&mut game, bear_legs, Some(Target::Card(bear)));
    settle(&mut game);
    assert_eq!(stats(&game, pirate), (3, 4));
    assert_eq!(stats(&game, bear), (0, 2));
    game.move_object(pirate_legs, Zone::Graveyard);
    game.move_object(bear_legs, Zone::Graveyard);
    assert_eq!(stats(&game, pirate), (3, 2));
    assert_eq!(stats(&game, bear), (2, 2));
    game.state.active = O;
    game.state.priority = O;
    declare(&mut game, &[pirate]);
    finish_unblocked(&mut game);
    let yes = Action::ChooseOptional { accept: true };
    reach(&mut game, |game| game.legal_actions().contains(&yes));
    assert_eq!(game.actor(), Some(O));
    act(&mut game, yes);
    settle(&mut game);
    assert_eq!(game.observe(O).players[O.index()].hand_count, 1);
    assert_eq!(game.observe(P).players[P.index()].hand_count, 0);

    game.state.active = P;
    step(&mut game, Step::End);
    settle(&mut game);
    assert_eq!(game.object_view(obsession).zone, Zone::Graveyard);
}

#[test]
fn blessed_combat_observers_use_the_true_dealer_and_distinct_merfolk() {
    let mut game = scenario(P);
    let brawler = put(&mut game, P, "Deadeye Brawler", Zone::Battlefield);
    let griffin = put(&mut game, P, "Resplendent Griffin", Zone::Battlefield);
    let herald = put(&mut game, P, "Mist-Cloaked Herald", Zone::Battlefield);
    let oracle = put(&mut game, P, "Seafloor Oracle", Zone::Battlefield);
    for _ in 0..6 {
        put(&mut game, P, "Island", Zone::Battlefield);
    }
    game.state_based_actions();
    assert!(game.observe(P).players[P.index()].citys_blessing);
    declare(&mut game, &[griffin, brawler, herald, oracle]);
    settle(&mut game);
    assert_eq!(game.counter_count(griffin, CounterKind::PlusOne), 1);
    finish_unblocked(&mut game);
    settle(&mut game);
    assert_eq!(game.observe(P).players[P.index()].hand_count, 3);
}

#[test]
fn tribal_modifiers_use_live_controller_subtype_and_attacker_status() {
    let mut game = scenario(P);
    let merfolk = put(&mut game, P, "Merfolk Mistbinder", Zone::Battlefield);
    let guardian = put(&mut game, P, "Sworn Guardian", Zone::Battlefield);
    let rival = put(&mut game, O, "Sworn Guardian", Zone::Battlefield);
    let lieutenant = put(&mut game, P, "Legion Lieutenant", Zone::Battlefield);
    let vampire = spawn(
        &mut game,
        P,
        Card::from_catalogue_id(5575),
        Zone::Battlefield,
    );
    let neckbreaker = put(&mut game, P, "Dire Fleet Neckbreaker", Zone::Battlefield);
    let pirate = put(&mut game, P, "Kitesail Corsair", Zone::Battlefield);
    assert_eq!(stats(&game, merfolk), (2, 2));
    assert_eq!(stats(&game, guardian), (2, 4));
    assert_eq!(stats(&game, rival), (1, 3));
    assert_eq!(stats(&game, lieutenant), (2, 2));
    assert_eq!(stats(&game, vampire), (2, 2));
    assert_eq!(stats(&game, pirate), (2, 1));
    declare(&mut game, &[guardian, neckbreaker, pirate]);
    assert_eq!(stats(&game, neckbreaker), (5, 2));
    assert_eq!(stats(&game, pirate), (4, 1));
    assert_eq!(stats(&game, guardian), (2, 4));
    game.remove_from_combat(pirate, game.object_ref(pirate));
    assert_eq!(stats(&game, pirate), (2, 1));
    game.move_object(lieutenant, Zone::Graveyard);
    assert_eq!(stats(&game, vampire), (1, 1));
}

#[test]
fn death_observers_use_actual_damage_and_departure_power() {
    let mut game = scenario(P);
    let elenda = put(&mut game, P, "Elenda, the Dusk Rose", Zone::Battlefield);
    let ceratops = put(&mut game, P, "Siegehorn Ceratops", Zone::Battlefield);
    let regisaur = put(&mut game, P, "Raging Regisaur", Zone::Battlefield);
    declare(&mut game, &[regisaur]);
    target(&mut game, Target::Card(ceratops));
    settle(&mut game);
    assert_eq!(game.counter_count(ceratops, CounterKind::PlusOne), 2);
    assert_eq!(stats(&game, ceratops), (4, 4));
    game.state.step = Step::Main2;
    game.give_priority();
    game.state.players[P.index()].mana = [8; 6];
    let murder = put(&mut game, P, "Murder", Zone::Hand);
    cast(&mut game, murder, Some(Target::Card(ceratops)));
    settle(&mut game);
    assert_eq!(game.counter_count(elenda, CounterKind::PlusOne), 1);
    let second = put(&mut game, P, "Murder", Zone::Hand);
    cast(&mut game, second, Some(Target::Card(elenda)));
    settle(&mut game);
    let tokens: Vec<_> = game
        .observe(P)
        .objects
        .into_iter()
        .filter(|row| {
            row.is_token()
                && row.zone == Zone::Battlefield
                && row.card == Card::from_catalogue_id(5575)
        })
        .collect();
    assert_eq!(tokens.len(), 2);
    assert!(
        tokens
            .iter()
            .all(|row| row.keywords.contains(Keywords::LIFELINK))
    );
}

#[test]
fn raid_copy_and_sprinter_use_an_actual_declaration() {
    let mut game = scenario(P);
    let donor = put(&mut game, O, "Soul of the Rapids", Zone::Battlefield);
    let raider = put(&mut game, P, "Protean Raider", Zone::Hand);
    let sprinter = put(&mut game, P, "Storm Fleet Sprinter", Zone::Hand);
    let mut unraided = game.clone();
    cast(&mut unraided, raider, None);
    settle(&mut unraided);
    assert_eq!(stats(&unraided, raider), (2, 2));
    assert_eq!(unraided.object_view(raider).name, "Protean Raider");

    cast(&mut game, sprinter, None);
    settle(&mut game);
    assert!(
        game.object_view(sprinter)
            .keywords
            .contains(Keywords::HASTE.union(Keywords::CANT_BE_BLOCKED))
    );
    declare(&mut game, &[sprinter]);
    step(&mut game, Step::Main2);
    game.state.players[P.index()].mana = [8; 6];
    cast(&mut game, raider, None);
    let copy = Action::ChooseEntryCopy {
        object: Some(game.object_ref(donor)),
    };
    reach(&mut game, |game| game.legal_actions().contains(&copy));
    act(&mut game, copy);
    settle(&mut game);
    assert_eq!(game.object_view(raider).card, game.object_view(donor).card);
    assert_eq!(game.object_view(raider).controller, P);
}

#[test]
fn attack_and_block_requirements_and_warkite_apply_to_exact_combat_objects() {
    let mut game = scenario(P);
    let raptor = put(&mut game, P, "Relentless Raptor", Zone::Battlefield);
    let marauder = put(&mut game, P, "Warkite Marauder", Zone::Battlefield);
    let defender = put(&mut game, O, "Serra Angel", Zone::Battlefield);
    game.add_counter(defender, CounterKind::PlusOne, 1);
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    reject(&mut game, Action::FinishAttackers);
    declare(&mut game, &[raptor, marauder]);
    assert!(!game.object_view(raptor).tapped);
    target(&mut game, Target::Card(defender));
    settle(&mut game);
    assert_eq!(stats(&game, defender), (1, 2));
    assert!(
        !game
            .object_view(defender)
            .keywords
            .contains(Keywords::FLYING)
    );
    game.begin_step(Step::Cleanup);
    game.finish_cleanup();
    assert_eq!(stats(&game, defender), (5, 5));
    assert!(
        game.object_view(defender)
            .keywords
            .contains(Keywords::FLYING)
    );

    let mut game = scenario(O);
    let bear = put(&mut game, O, "Grizzly Bears", Zone::Battlefield);
    let raptor = put(&mut game, P, "Relentless Raptor", Zone::Battlefield);
    declare(&mut game, &[bear]);
    reach(&mut game, |game| game.state.pending == Pending::Blockers);
    reject(&mut game, Action::FinishBlockers);
    act(
        &mut game,
        Action::Block {
            blocker: raptor,
            attacker: bear,
        },
    );
    act(&mut game, Action::FinishBlockers);
}
