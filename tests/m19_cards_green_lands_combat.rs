//! Actual Core Set 2019 green creatures, combat effects and activations.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

fn advance(game: &mut Game, ready: impl Fn(&Game) -> bool) {
    for _ in 0..28 {
        if ready(game) {
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::Pass | Action::PutTrigger { .. } | Action::AssignDamage { .. }
            )
        });
    }
    panic!("combat decision was not reached");
}

fn attack_with(game: &mut Game, cards: &[CardId]) {
    game.begin_step(Step::BeginCombat);
    game.give_priority();
    advance(game, |game| game.state.pending == Pending::Attackers);
    for &card in cards {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
    advance(game, |game| game.state.pending == Pending::Blockers);
}

fn activate(game: &mut Game, card: CardId, target: Option<CardId>) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    if let Some(card) = target {
        act(
            game,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
    settle(game);
}

#[test]
fn ordinary_green_creatures_enter_with_their_printed_rules() {
    let player = Player::P0;
    for (name, base, keywords) in [
        ("Giant Spider", (2, 4), Keywords::REACH),
        ("Thornhide Wolves", (4, 5), Keywords::NONE),
        ("Vigilant Baloth", (5, 5), Keywords::VIGILANCE),
        (
            "Wall of Vines",
            (0, 3),
            Keywords::DEFENDER.union(Keywords::REACH),
        ),
    ] {
        let mut game = scenario(player);
        let card = put(&mut game, player, name, Zone::Hand);
        cast(&mut game, card, None);
        settle(&mut game);
        assert_eq!(game.object_view(card).zone, Zone::Battlefield);
        assert_eq!(stats(&game, card), base, "{name}");
        assert_eq!(game.keywords(card), keywords, "{name}");
        if keywords == Keywords::NONE {
            assert!(!game.object_has_rules_abilities(card), "{name}");
        } else if keywords.contains(Keywords::REACH) {
            let flier = put(
                &mut game,
                player.other(),
                "Healer's Hawk",
                Zone::Battlefield,
            );
            game.state.active = player.other();
            assert!(game.can_block_pair(card, flier), "{name}");
        } else if keywords.contains(Keywords::VIGILANCE) {
            game.state.objects[card as usize].summoning_sick = false;
            attack_with(&mut game, &[card]);
            assert!(!game.object_view(card).tapped);
        }
    }
}

#[test]
fn daggerback_basilisk_can_trade_with_a_larger_blocker() {
    let player = Player::P0;
    let mut game = scenario(player);
    let basilisk = put(&mut game, player, "Daggerback Basilisk", Zone::Battlefield);
    let blocker = put(
        &mut game,
        player.other(),
        "Centaur Courser",
        Zone::Battlefield,
    );
    attack_with(&mut game, &[basilisk]);
    act(
        &mut game,
        Action::Block {
            blocker,
            attacker: basilisk,
        },
    );
    act(&mut game, Action::FinishBlockers);
    advance(&mut game, |game| game.state.step == Step::Main2);
    assert_eq!(game.object_view(basilisk).zone, Zone::Graveyard);
    assert_eq!(game.object_view(blocker).zone, Zone::Graveyard);
}

#[test]
fn ghastbark_twins_can_block_two_attackers_but_not_three() {
    let player = Player::P0;
    let mut game = scenario(player);
    let twins = put(
        &mut game,
        player.other(),
        "Ghastbark Twins",
        Zone::Battlefield,
    );
    let attackers = ["Bear Cub", "Grizzly Bears", "Hill Giant"]
        .map(|name| put(&mut game, player, name, Zone::Battlefield));
    attack_with(&mut game, &attackers);
    for &attacker in &attackers[..2] {
        act(
            &mut game,
            Action::Block {
                blocker: twins,
                attacker,
            },
        );
    }
    reject(
        &mut game,
        Action::Block {
            blocker: twins,
            attacker: attackers[2],
        },
    );
    assert!(game.legal_actions().contains(&Action::FinishBlockers));
    assert!(game.keywords(twins).contains(Keywords::TRAMPLE));
    assert_eq!(stats(&game, twins), (7, 7));
}

#[test]
fn declare_dominance_requires_each_able_blocker_for_the_pumped_attacker() {
    let player = Player::P0;
    let mut game = scenario(player);
    let attacker = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let blockers = ["Bear Cub", "Grizzly Bears"]
        .map(|name| put(&mut game, player.other(), name, Zone::Battlefield));
    let tapped = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    game.state.objects[tapped as usize].tapped = true;
    let spell = put(&mut game, player, "Declare Dominance", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(attacker)));
    settle(&mut game);
    assert_eq!(stats(&game, attacker), (5, 5));
    attack_with(&mut game, &[attacker]);
    reject(&mut game, Action::FinishBlockers);
    for blocker in blockers {
        act(&mut game, Action::Block { blocker, attacker });
    }
    assert!(game.legal_actions().contains(&Action::FinishBlockers));
}

#[test]
fn ghirapur_guide_tests_the_blockers_current_power() {
    let player = Player::P0;
    let mut game = scenario(player);
    let guide = put(&mut game, player, "Ghirapur Guide", Zone::Battlefield);
    let attacker = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let weak = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let strong = put(
        &mut game,
        player.other(),
        "Centaur Courser",
        Zone::Battlefield,
    );
    activate(&mut game, guide, Some(attacker));
    assert!(!game.can_block_pair(weak, attacker));
    assert!(game.can_block_pair(strong, attacker));
    assert!(game.can_block_pair(weak, guide));

    game.add_counter(weak, CounterKind::PlusOne, 1);
    attack_with(&mut game, &[attacker]);
    act(
        &mut game,
        Action::Block {
            blocker: weak,
            attacker,
        },
    );
    assert!(game.legal_actions().contains(&Action::FinishBlockers));
}

#[test]
fn goreclaw_reduces_cast_cost_and_pumps_only_the_qualified_attack_cohort() {
    let player = Player::P0;
    let mut game = scenario(player);
    let goreclaw = put(
        &mut game,
        player,
        "Goreclaw, Terror of Qal Sisma",
        Zone::Battlefield,
    );
    let large = put(&mut game, player, "Colossal Dreadmaw", Zone::Hand);
    let below = put(&mut game, player, "Centaur Courser", Zone::Battlefield);
    let enemy = put(
        &mut game,
        player.other(),
        "Colossal Dreadmaw",
        Zone::Battlefield,
    );
    game.state.players[player.index()].mana = [0, 0, 0, 0, 2, 2];
    cast(&mut game, large, None);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
    assert_eq!(stats(&game, large), (6, 6));

    attack_with(&mut game, &[goreclaw]);
    assert_eq!(stats(&game, goreclaw), (5, 4));
    assert_eq!(stats(&game, large), (7, 7));
    assert!(game.keywords(goreclaw).contains(Keywords::TRAMPLE));
    assert_eq!(stats(&game, below), (3, 3));
    assert!(!game.keywords(below).contains(Keywords::TRAMPLE));
    assert_eq!(stats(&game, enemy), (6, 6));
}

#[test]
fn hungering_hydra_enters_with_x_and_grows_only_from_survived_damage() {
    let player = Player::P0;
    let mut game = scenario(player);
    let hydra = put(&mut game, player, "Hungering Hydra", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: hydra });
    act(&mut game, Action::ChooseX { value: 3 });
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(hydra, CounterKind::PlusOne), 3);
    let shock = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Card(hydra)));
    settle(&mut game);
    assert_eq!(game.counter_count(hydra, CounterKind::PlusOne), 5);
    assert_eq!(game.object_view(hydra).damage, 2);

    let mut lethal = game.clone();
    let spell = put(&mut lethal, player, "Lightning Strike", Zone::Hand);
    cast(&mut lethal, spell, Some(Target::Card(hydra)));
    settle(&mut lethal);
    assert_eq!(lethal.object_view(hydra).zone, Zone::Graveyard);

    game.state.objects[hydra as usize].summoning_sick = false;
    let blockers = ["Bear Cub", "Grizzly Bears"]
        .map(|name| put(&mut game, player.other(), name, Zone::Battlefield));
    attack_with(&mut game, &[hydra]);
    act(
        &mut game,
        Action::Block {
            blocker: blockers[0],
            attacker: hydra,
        },
    );
    reject(
        &mut game,
        Action::Block {
            blocker: blockers[1],
            attacker: hydra,
        },
    );
}

#[test]
fn ursine_champion_replaces_its_creature_types_and_obeys_the_turn_limit() {
    let player = Player::P0;
    let mut game = scenario(player);
    let champion = put(&mut game, player, "Ursine Champion", Zone::Battlefield);
    activate(&mut game, champion, None);
    assert_eq!(stats(&game, champion), (5, 5));
    assert!(game.object_view(champion).has_subtype("Bear"));
    assert!(game.object_view(champion).has_subtype("Berserker"));
    assert!(!game.object_view(champion).has_subtype("Human"));
    reject(
        &mut game,
        Action::AnnounceActivate {
            card: champion,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    game.finish_cleanup();
    assert_eq!(stats(&game, champion), (2, 2));
    assert!(game.object_view(champion).has_subtype("Human"));
    assert!(!game.object_view(champion).has_subtype("Bear"));
}

#[test]
fn vine_mare_ignores_black_blockers_and_rejects_opposing_spell_targets() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let mare = put(&mut game, player, "Vine Mare", Zone::Battlefield);
    let black = put(&mut game, opponent, "Pestilent Spirit", Zone::Battlefield);
    let multicolor = put(
        &mut game,
        opponent,
        "Basilica Bell-Haunt",
        Zone::Battlefield,
    );
    let green = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    assert!(!game.can_block_pair(black, mare));
    assert!(!game.can_block_pair(multicolor, mare));
    assert!(game.can_block_pair(green, mare));

    let shock = put(&mut game, opponent, "Shock", Zone::Hand);
    game.state.priority = opponent;
    act(&mut game, Action::AnnounceCast { card: shock });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(mare),
        },
    );
}
