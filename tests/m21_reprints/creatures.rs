use super::{announce_activation, finish_targets, pass_pair};
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn target(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
    finish_targets(game);
}

#[test]
fn battle_rattle_shaman_offers_an_optional_boost_at_its_own_combat() {
    let player = Player::P0;
    for accept in [false, true] {
        let mut game = scenario(player);
        put(&mut game, player, "Battle-Rattle Shaman", Zone::Battlefield);
        let creature = put(
            &mut game,
            player.other(),
            "Grizzly Bears",
            Zone::Battlefield,
        );
        game.begin_step(Step::BeginCombat);
        game.prepare_triggers();
        target(&mut game, Target::Card(creature));
        pass_pair(&mut game);
        act(&mut game, Action::ChooseOptional { accept });
        settle(&mut game);
        assert_eq!(stats(&game, creature), (if accept { 4 } else { 2 }, 2));
        game.begin_step(Step::End);
        pass_pair(&mut game);
        assert_eq!(stats(&game, creature), (2, 2));
    }

    let mut game = scenario(player.other());
    put(&mut game, player, "Battle-Rattle Shaman", Zone::Battlefield);
    game.begin_step(Step::BeginCombat);
    game.prepare_triggers();
    assert!(game.state.stack.is_empty());
    assert!(game.state.announcing.is_none());
}

#[test]
fn skeleton_archer_deals_one_to_the_exact_chosen_any_target() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let archer = put(&mut game, player, "Skeleton Archer", Zone::Hand);
    let creature = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    cast(&mut game, archer, None);
    pass_pair(&mut game);
    let mut player_hit = game.clone();
    target(&mut player_hit, Target::Player(opponent));
    settle(&mut player_hit);
    assert_eq!(player_hit.state.players[opponent.index()].life, 19);
    assert_eq!(player_hit.object_view(creature).damage, 0);

    target(&mut game, Target::Card(creature));
    let mut stale = game.clone();
    stale.move_object(creature, Zone::Exile);
    stale.move_object(creature, Zone::Battlefield);
    settle(&mut stale);
    assert_eq!(stale.object_view(creature).damage, 0);
    settle(&mut game);
    assert_eq!(game.object_view(creature).damage, 1);
    assert_eq!(game.state.players[opponent.index()].life, 20);
}

#[test]
fn heartfire_immolator_uses_its_last_prowess_power_after_sacrificing_itself() {
    let player = Player::P0;
    let opponent = player.other();
    for walker in [false, true] {
        let mut game = scenario(player);
        let immolator = put(&mut game, player, "Heartfire Immolator", Zone::Battlefield);
        let target_card = put(
            &mut game,
            opponent,
            if walker {
                "Elspeth, Storm Slayer"
            } else {
                "Hill Giant"
            },
            Zone::Battlefield,
        );
        if walker {
            game.add_counter(target_card, CounterKind::Loyalty, 4);
        }
        let draw = put(&mut game, player, "Quick Study", Zone::Hand);
        cast(&mut game, draw, None);
        settle(&mut game);
        assert_eq!(stats(&game, immolator), (3, 3));
        game.state.players[player.index()].mana = [0, 0, 0, 1, 0, 0];
        announce_activation(&mut game, immolator, 0);
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(opponent),
            },
        );
        target(&mut game, Target::Card(target_card));
        pay(&mut game);
        assert_eq!(game.state.players[player.index()].mana, [0; 6]);
        assert_eq!(game.object_view(immolator).zone, Zone::Graveyard);
        settle(&mut game);
        if walker {
            assert_eq!(game.object_view(target_card).counters.loyalty, 1);
        } else {
            assert_eq!(game.object_view(target_card).zone, Zone::Graveyard);
        }
    }
}

#[test]
fn fierce_empath_searches_privately_and_reveals_only_the_qualifying_creature() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let cheap_creature = put(&mut game, player, "Serra Angel", Zone::Library);
    let costly_noncreature = put(&mut game, player, "Portal to Phyrexia", Zone::Library);
    let qualified = put(&mut game, player, "Massacre Wurm", Zone::Library);
    let empath = put(&mut game, player, "Fierce Empath", Zone::Hand);
    let rng = game.state.rng;
    cast(&mut game, empath, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    let mut declined = game.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    assert_eq!(declined.state.rng, rng);
    assert_eq!(declined.object_view(qualified).zone, Zone::Library);

    act(&mut game, Action::ChooseOptional { accept: true });
    assert!(game.observe(opponent).search_choice.is_none());
    for card in [cheap_creature, costly_noncreature] {
        reject(&mut game, Action::ChooseSearch { card });
    }
    act(&mut game, Action::ChooseSearch { card: qualified });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    settle(&mut game);
    assert_ne!(game.state.rng, rng);
    assert_eq!(game.object_view(qualified).zone, Zone::Hand);
    let view = game.observe(opponent);
    assert!(view.known_hand.contains(&game.object_ref(qualified)));
    assert!(
        view.objects
            .iter()
            .all(|object| object.id != cheap_creature && object.id != costly_noncreature)
    );
}

#[test]
fn shipwreck_dowser_returns_an_own_instant_or_sorcery_and_grows_when_it_is_recast() {
    let player = Player::P0;
    for spell_name in ["Shock", "Crash Through"] {
        let mut game = scenario(player);
        let dowser = put(&mut game, player, "Shipwreck Dowser", Zone::Hand);
        let own = put(&mut game, player, spell_name, Zone::Graveyard);
        let wrong_type = put(&mut game, player, "Grizzly Bears", Zone::Graveyard);
        let wrong_owner = put(&mut game, player.other(), "Opt", Zone::Graveyard);
        cast(&mut game, dowser, None);
        pass_pair(&mut game);
        for card in [wrong_type, wrong_owner] {
            reject(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(card),
                },
            );
        }
        target(&mut game, Target::Card(own));
        settle(&mut game);
        assert_eq!(game.object_view(own).zone, Zone::Hand);
        assert_eq!(stats(&game, dowser), (3, 3));
        cast(
            &mut game,
            own,
            (spell_name == "Shock").then_some(Target::Player(player.other())),
        );
        settle(&mut game);
        assert_eq!(stats(&game, dowser), (4, 4));
    }
}

#[test]
fn garruks_uprising_checks_current_power_and_grants_trample_to_current_own_creatures() {
    let player = Player::P0;
    for starting_power in [false, true] {
        let mut game = scenario(player);
        let already = put(
            &mut game,
            player,
            if starting_power {
                "Serra Angel"
            } else {
                "Grizzly Bears"
            },
            Zone::Battlefield,
        );
        let opponent = put(&mut game, player.other(), "Serra Angel", Zone::Battlefield);
        let uprising = put(&mut game, player, "Garruk's Uprising", Zone::Hand);
        let later = put(&mut game, player, "Serra Angel", Zone::Hand);
        let small = put(&mut game, player, "Grizzly Bears", Zone::Hand);
        cast(&mut game, uprising, None);
        settle(&mut game);
        assert_eq!(
            game.state.players[player.index()].cards_drawn_this_turn,
            u64::from(starting_power)
        );
        assert!(
            game.object_view(already)
                .keywords
                .contains(Keywords::TRAMPLE)
        );
        assert!(
            !game
                .object_view(opponent)
                .keywords
                .contains(Keywords::TRAMPLE)
        );
        cast(&mut game, small, None);
        settle(&mut game);
        assert_eq!(
            game.state.players[player.index()].cards_drawn_this_turn,
            u64::from(starting_power)
        );
        cast(&mut game, later, None);
        settle(&mut game);
        assert_eq!(
            game.state.players[player.index()].cards_drawn_this_turn,
            u64::from(starting_power) + 1
        );
        assert!(game.object_view(later).keywords.contains(Keywords::TRAMPLE));
    }
}

fn cast_hydra(game: &mut Game, card: CardId, x: u32) {
    act(game, Action::AnnounceCast { card });
    act(game, Action::ChooseX { value: x });
    pay(game);
    settle(game);
}

#[test]
fn wildwood_scourge_counts_a_multi_counter_event_once_and_ignores_another_hydra() {
    let player = Player::P0;
    let mut game = scenario(player);
    let scourge = put(&mut game, player, "Wildwood Scourge", Zone::Hand);
    let other_hydra = put(&mut game, player, "Wildwood Scourge", Zone::Hand);
    let bear = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    for (card, x) in [(scourge, 3), (other_hydra, 2)] {
        cast_hydra(&mut game, card, x);
        assert_eq!(game.object_view(card).counters.plus_one, u64::from(x));
    }
    assert_eq!(game.object_view(scourge).counters.plus_one, 3);
    for (recipient, expected_growth) in [(other_hydra, 0), (bear, 1)] {
        let charm = put(&mut game, player, "Archenemy's Charm", Zone::Hand);
        game.state.players[player.index()].mana = [0, 0, 3, 0, 0, 0];
        act(&mut game, Action::AnnounceCast { card: charm });
        act(&mut game, Action::ChooseMode { mode: 2 });
        target(&mut game, Target::Card(recipient));
        pay(&mut game);
        pass_pair(&mut game);
        if recipient == bear {
            let triggers: Vec<_> = game.state.ordering_triggers.iter().collect();
            assert_eq!(triggers.len(), 2);
            for source in [scourge, other_hydra] {
                assert!(
                    triggers
                        .iter()
                        .any(|trigger| trigger.source.unwrap().id == source)
                );
            }
            let first = triggers[0].id;
            act(&mut game, Action::PutTrigger { id: first });
        } else {
            assert!(game.state.stack.is_empty());
        }
        settle(&mut game);
        assert_eq!(
            game.object_view(scourge).counters.plus_one,
            3 + expected_growth
        );
    }
    assert_eq!(game.object_view(other_hydra).counters.plus_one, 5);
    assert_eq!(game.object_view(bear).counters.plus_one, 2);
}
