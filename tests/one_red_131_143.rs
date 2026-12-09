//! Red Phyrexia scenarios for collector numbers 131–143.

use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn furnace_punisher_looks_for_basic_lands_under_the_upkeep_players_control() {
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let source = put(
            &mut game,
            player.other(),
            "Furnace Punisher",
            Zone::Battlefield,
        );
        put(&mut game, player, "Raucous Theater", Zone::Battlefield);
        put(&mut game, player, "Mountain", Zone::Battlefield);
        put(&mut game, player.other(), "Mountain", Zone::Battlefield);
        put(&mut game, player.other(), "Forest", Zone::Battlefield);
        assert!(game.keywords(source).contains(Keywords::MENACE));
        game.begin_step(Step::Upkeep);
        game.prepare_triggers();
        let mut saved = game.clone();
        put(&mut saved, player, "Island", Zone::Battlefield);
        settle(&mut saved);
        assert_eq!(saved.state.players[player.index()].life, 20);
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].life, 18);
        assert_eq!(game.state.players[player.other().index()].life, 20);
    }
}

#[test]
fn halberd_tracks_the_turn_and_slash_samples_toxic_at_resolution() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let halberd = put(&mut game, player, "Hexgold Halberd", Zone::Hand);
    let victim = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let slash = put(&mut game, player, "Hexgold Slash", Zone::Hand);
    cast(&mut game, halberd, None);
    settle(&mut game);
    let rebel = game.controlled_token_ids(player).next().unwrap();
    let combat = Keywords::FIRST_STRIKE.union(Keywords::TRAMPLE);
    assert!(game.keywords(rebel).contains(combat));
    let mut next = game.clone();
    next.state.active = opponent;
    assert!(!next.keywords(rebel).intersects(combat));
    cast(&mut game, slash, Some(Target::Card(victim)));
    let mut unmodified = game.clone();
    settle(&mut unmodified);
    assert_eq!(unmodified.object_view(victim).damage, 2);
    game.grant_toxic(
        &[victim],
        game.object_ref(halberd),
        1,
        AnimationDuration::EndOfTurn,
    );
    settle(&mut game);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
}

#[test]
fn free_from_flesh_counts_one_oiled_permanent_and_sprinter_can_pay_to_stay() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let sprinter = put(&mut game, player, "Magmatic Sprinter", Zone::Hand);
    let cackler = put(&mut game, player, "Kuldotha Cackler", Zone::Battlefield);
    let free = put(&mut game, player, "Free from Flesh", Zone::Hand);
    let opposing = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    game.add_counter(opposing, CounterKind::Oil, 7);
    cast(&mut game, sprinter, None);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(sprinter),
        },
    );
    settle(&mut game);
    assert_eq!(game.counter_count(sprinter, CounterKind::Oil), 2);
    assert!(game.keywords(sprinter).contains(Keywords::HASTE));

    game.begin_step(Step::Attackers);
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: cackler });
    act(&mut game, Action::FinishAttackers);
    cast(&mut game, free, Some(Target::Card(cackler)));
    settle(&mut game);
    assert_eq!(game.counter_count(cackler, CounterKind::Oil), 2);
    assert_eq!(stats(&game, cackler), (6, 5));

    game.begin_step(Step::End);
    game.prepare_triggers();
    pass_pair(&mut game);
    let mut declined = game.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    assert_eq!(declined.object_view(sprinter).zone, Zone::Hand);
    act(&mut game, Action::ChooseOptional { accept: true });
    assert!(game.on_battlefield(sprinter));
    assert_eq!(game.counter_count(sprinter, CounterKind::Oil), 0);
}

#[test]
fn demolition_checks_control_even_if_destruction_fails_and_blast_stops_later_blockers() {
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let demolition = put(&mut game, player, "Gleeful Demolition", Zone::Hand);
    let artifact = put(&mut game, opponent, "Short Bow", Zone::Battlefield);
    let blast = put(&mut game, player, "Hazardous Blast", Zone::Hand);
    let enemy = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let attacker = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let object = game.object_ref(artifact);
    game.grant_keyword_effects(&[artifact], object, Keywords::INDESTRUCTIBLE);
    cast(&mut game, demolition, Some(Target::Card(artifact)));
    game.record_control(object, player, None);
    settle(&mut game);
    assert!(game.on_battlefield(artifact));
    assert_eq!(game.controlled_token_ids(player).count(), 3);

    cast(&mut game, blast, None);
    settle(&mut game);
    assert_eq!(game.object_view(enemy).damage, 1);
    let late = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    assert!(!game.can_block_pair(late, attacker));
    assert_eq!(game.object_view(late).damage, 0);
}

#[test]
fn nahiris_sacrifice_declares_the_nonmana_x_and_locks_the_division() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Nahiri's Sacrifice", Zone::Hand);
    let fuel = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let first = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let second = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    game.state.players[player.index()].mana = [0, 0, 0, 1, 0, 1];
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(&mut game, Action::ChooseX { value: 3 });
    act(&mut game, Action::ChooseX { value: 4 });
    for target in [first, second] {
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
    }
    act(&mut game, Action::FinishTargets);
    act(&mut game, Action::AllocateTargetAmount { amount: 2 });
    act(&mut game, Action::AllocateTargetAmount { amount: 2 });
    assert!(game.on_battlefield(fuel));
    act(&mut game, Action::BeginOrderedCosts);
    for cost in [CastCostClause::Additional, CastCostClause::Mana] {
        let clause = game
            .observe(player)
            .cast_costs
            .unwrap()
            .clauses
            .iter()
            .position(|row| row.clause == cost && !row.paid)
            .unwrap() as u16;
        act(&mut game, Action::ChooseCastCost { clause });
        if cost == CastCostClause::Additional {
            let object = game.object_ref(fuel);
            act(&mut game, Action::ChooseAdditionalCost { object });
        } else {
            pay(&mut game);
        }
    }
    assert_eq!(game.object_view(fuel).zone, Zone::Graveyard);
    assert_eq!(game.state.stack.last().unwrap().mana_value(), 2);
    settle(&mut game);
    assert_eq!(game.object_view(first).damage, 2);
    assert_eq!(game.object_view(second).damage, 2);
}
