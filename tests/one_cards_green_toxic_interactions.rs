use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn activation(card: CardId, counter_payment: Counters) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment,
    }
}

fn poison(game: &Game, player: Player) -> u64 {
    game.observe(player).players[player.index()].poison_counters
}

#[test]
fn one_green_toxic_interaction_bite_deals_one_way_damage_and_poison_independently() {
    let p = Player::P0;
    for removes in [0, 1, 2] {
        let mut game = scenario(p);
        let dealer = put(&mut game, p, "Ichorspit Basilisk", Zone::Battlefield);
        let victim = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
        let source = put(&mut game, p, "Infectious Bite", Zone::Hand);
        announce(
            &mut game,
            source,
            &[Target::Card(dealer), Target::Card(victim)],
        );
        if removes >= 1 {
            game.move_object(dealer, Zone::Hand);
        }
        if removes == 2 {
            game.move_object(victim, Zone::Hand);
        }
        settle(&mut game);
        assert_eq!(poison(&game, p.other()), u64::from(removes != 2));
        assert_eq!(
            game.object_view(victim).zone,
            [Zone::Graveyard, Zone::Battlefield, Zone::Hand][removes]
        );
        assert_eq!(game.object_view(dealer).damage, 0);
    }
}

#[test]
fn one_green_toxic_interaction_mantle_flashes_in_and_conditions_hexproof_on_toxic() {
    let p = Player::P1;
    for (name, gets_hexproof) in [("Ichorspit Basilisk", true), ("Grizzly Bears", false)] {
        let mut game = scenario(p.other());
        let creature = put(&mut game, p, name, Zone::Battlefield);
        let (power, toughness) = stats(&game, creature);
        let source = put(&mut game, p, "Maze's Mantle", Zone::Hand);
        act(&mut game, Action::Pass);
        cast(&mut game, source, Some(Target::Card(creature)));
        settle(&mut game);
        assert_eq!(
            game.object_view(source).attached_to,
            Some(game.object_ref(creature))
        );
        assert_eq!(stats(&game, creature), (power + 2, toughness + 2));
        assert_eq!(
            game.object_view(creature)
                .keywords
                .contains(Keywords::HEXPROOF),
            gets_hexproof
        );
        game.finish_cleanup();
        assert!(
            !game
                .object_view(creature)
                .keywords
                .contains(Keywords::HEXPROOF)
        );
        assert_eq!(stats(&game, creature), (power + 2, toughness + 2));
    }
}

#[test]
fn one_green_toxic_interaction_assault_grows_own_creatures_and_poisons_each_blocker_controller() {
    let p = Player::P0;
    let mut game = scenario(p);
    let attackers = [(); 2].map(|()| put(&mut game, p, "Grizzly Bears", Zone::Battlefield));
    let blockers = [(); 2].map(|()| put(&mut game, p.other(), "Hill Giant", Zone::Battlefield));
    let source = put(&mut game, p, "Noxious Assault", Zone::Hand);
    cast(&mut game, source, None);
    settle(&mut game);
    assert_eq!(stats(&game, attackers[0]), (4, 4));
    assert_eq!(stats(&game, blockers[0]), (3, 3));
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    for card in attackers {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    passes(&mut game);
    for (blocker, attacker) in blockers.into_iter().zip(attackers) {
        act(&mut game, Action::Block { blocker, attacker });
    }
    act(&mut game, Action::FinishBlockers);
    for _ in 0..2 {
        if matches!(game.state.pending, Pending::OrderTriggers { .. }) {
            choose(&mut game, |a| matches!(a, Action::PutTrigger { .. }));
        }
    }
    let exact_blocker = game.object_ref(blockers[0]);
    game.record_control(exact_blocker, p, None);
    assert_eq!(game.object_view(blockers[0]).controller, p);
    game.move_object(blockers[0], Zone::Hand);
    game.move_object(blockers[0], Zone::Battlefield);
    assert_ne!(game.object_ref(blockers[0]), exact_blocker);
    assert_eq!(game.object_view(blockers[0]).controller, p.other());
    settle(&mut game);
    assert_eq!(poison(&game, p), 1);
    assert_eq!(poison(&game, p.other()), 1);
}

#[test]
fn one_green_toxic_interaction_nurse_grants_only_to_other_qualified_creatures_once() {
    let p = Player::P1;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Plague Nurse", Zone::Battlefield);
    let allied = put(&mut game, p, "Branchblight Stalker", Zone::Battlefield);
    let plain = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(
        &mut game,
        p.other(),
        "Branchblight Stalker",
        Zone::Battlefield,
    );
    act(&mut game, activation(source, Counters::default()));
    pay(&mut game);
    reject(&mut game, activation(source, Counters::default()));
    settle(&mut game);
    let late = put(&mut game, p, "Branchblight Stalker", Zone::Battlefield);
    assert_eq!(
        [source, allied, plain, enemy, late].map(|id| game.object_view(id).toxic),
        [2, 3, 0, 2, 2]
    );
    game.finish_cleanup();
    assert_eq!(game.object_view(allied).toxic, 2);
}

#[test]
fn one_green_toxic_interaction_rotpriest_counts_each_distinct_controlled_creature() {
    let p = Player::P0;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Venerated Rotpriest", Zone::Battlefield);
    let ally = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    let spell = put(&mut game, p, "Tandem Takedown", Zone::Hand);
    assert_eq!(game.object_view(source).toxic, 1);
    announce(
        &mut game,
        spell,
        &[
            Target::Card(source),
            Target::Card(ally),
            Target::Card(enemy),
        ],
    );
    for _ in 0..8 {
        match game.state.pending {
            Pending::OrderTriggers { .. } => {
                choose(&mut game, |a| matches!(a, Action::PutTrigger { .. }))
            }
            Pending::Targets { .. } => {
                reject(
                    &mut game,
                    Action::ChooseTarget {
                        target: Target::Player(p),
                    },
                );
                act(
                    &mut game,
                    Action::ChooseTarget {
                        target: Target::Player(p.other()),
                    },
                );
            }
            Pending::Priority => break,
            other => panic!("unexpected Rotpriest choice {other:?}"),
        }
    }
    settle(&mut game);
    assert_eq!(poison(&game, p.other()), 2);
}

#[test]
fn one_green_toxic_interaction_hatchery_tokens_and_corrupted_nontargeted_choice() {
    let p = Player::P1;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Goliath Hatchery", Zone::Hand);
    let toxic = put(&mut game, p, "Branchblight Stalker", Zone::Battlefield);
    let plain = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let other = put(
        &mut game,
        p.other(),
        "Branchblight Stalker",
        Zone::Battlefield,
    );
    cast(&mut game, source, None);
    settle(&mut game);
    let tokens: Vec<_> = game
        .observe(p)
        .objects
        .into_iter()
        .filter(|o| o.zone == Zone::Battlefield && o.is_token())
        .collect();
    assert_eq!(tokens.len(), 2);
    for token in tokens {
        assert_eq!(
            (token.power, token.toughness, token.colors, token.toxic),
            (3, 3, 16, 1)
        );
        assert!(token.has_subtype("Phyrexian") && token.has_subtype("Beast"));
    }
    game.state.players[p.other().index()].poison_counters = 2;
    game.begin_step(Step::Upkeep);
    game.prepare_triggers();
    assert!(game.state.stack.is_empty());
    game.state.players[p.other().index()].poison_counters = 3;
    game.begin_step(Step::Upkeep);
    game.prepare_triggers();
    let mut loses_corrupted = game.clone();
    loses_corrupted.state.players[p.other().index()].poison_counters = 2;
    settle(&mut loses_corrupted);
    passes(&mut game);
    let other = game.object_ref(other);
    reject(&mut game, Action::ChooseEffectObject { object: other });
    let mut none = game.clone();
    let object = none.object_ref(plain);
    act(&mut none, Action::ChooseEffectObject { object });
    let object = game.object_ref(toxic);
    act(&mut game, Action::ChooseEffectObject { object });
    assert_eq!(none.state.players[p.index()].cards_drawn_this_turn, 0);
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 2);
}
