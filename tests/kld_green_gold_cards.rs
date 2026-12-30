//! Kaladesh green and multicolor cards through their authored rules.

use crate::support::*;
use rustmage::Card;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;
const ENERGY: PlayerCounterKind = PlayerCounterKind::Energy;
const BEAST: Card = Card::from_catalogue_id(17850);
const CONSTRUCT: Card = Card::from_catalogue_id(17851);
const NISSA_EMBLEM: Card = Card::from_catalogue_id(17852);
const SERVO: Card = Card::from_catalogue_id(5487);
const THOPTER: Card = Card::from_catalogue_id(5266);

fn name(label: &str) -> Card {
    Card::from_name(label).unwrap_or_else(|| panic!("missing card {label}"))
}

fn hand(game: &mut Game, actor: Player, label: &str) -> CardId {
    spawn(game, actor, name(label), Zone::Hand)
}

fn cast_from_hand(game: &mut Game, actor: Player, label: &str) -> CardId {
    let card = hand(game, actor, label);
    cast(game, card, None);
    card
}

fn enter(game: &mut Game, actor: Player, label: &str) -> CardId {
    let card = cast_from_hand(game, actor, label);
    settle(game);
    assert!(game.on_battlefield(card), "{label}");
    card
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn activate(game: &mut Game, card: CardId, ability: u16) {
    act(game, activation(card, ability));
}

fn activation(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn energy(game: &Game, player: Player) -> u64 {
    game.state.players[player.index()].player_counter(ENERGY)
}

fn life(game: &Game, player: Player) -> i128 {
    game.state.players[player.index()].life
}

fn tokens(game: &Game, actor: Player, card: Card) -> Vec<CardId> {
    game.observe(actor)
        .objects
        .iter()
        .filter(|object| {
            object.zone == Zone::Battlefield && object.controller == actor && object.card == card
        })
        .map(|object| object.id)
        .collect()
}

fn attackers(game: &mut Game, cards: &[CardId]) {
    game.begin_step(Step::BeginCombat);
    pass_pair(game);
    for &card in cards {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
}

fn reach_end_combat(game: &mut Game) {
    for _ in 0..16 {
        if game.state.step == Step::EndCombat && game.state.stack.is_empty() {
            return;
        }
        choose(game, |action| {
            matches!(action, Action::Pass | Action::FinishBlockers)
        });
    }
    panic!("combat did not finish");
}

#[test]
fn stomper_and_judge_use_fixed_life_and_distinct_creature_counts() {
    let mut game = scenario(P);
    let first = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    let other = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let land = put(&mut game, P, "Forest", Zone::Battlefield);
    let spare = put(&mut game, P, "Ornithopter", Zone::Battlefield);
    for (card, kind, amount) in [
        (first, CounterKind::PlusOne, 2),
        (second, CounterKind::PlusOne, 1),
        (other, CounterKind::PlusOne, 1),
        (land, CounterKind::PlusOne, 1),
        (spare, CounterKind::Stun, 1),
    ] {
        game.add_counter(card, kind, amount);
    }
    let top = game.state.players[P.index()]
        .library
        .last()
        .copied()
        .unwrap();
    let next = game.state.players[P.index()].library[6];

    let stomper = enter(&mut game, P, "Arborback Stomper");
    assert_eq!(life(&game, P), 25);
    assert_eq!(stats(&game, stomper), (5, 4));
    assert!(game.keywords(stomper).contains(Keywords::TRAMPLE));
    let judge = enter(&mut game, P, "Armorcraft Judge");
    assert_eq!(stats(&game, judge), (3, 3));
    assert_eq!(game.state.players[P.index()].library.len(), 6);
    for card in [top, next] {
        assert_eq!(game.object_view(card).zone, Zone::Hand);
    }
}

#[test]
fn energy_entry_and_paid_activations_use_the_player_reserve() {
    for actor in [P, Q] {
        let mut game = scenario(actor);
        let sage = enter(&mut game, actor, "Sage of Shaila's Claim");
        assert_eq!(stats(&game, sage), (2, 1));
        let virtuoso = enter(&mut game, actor, "Whirler Virtuoso");
        assert_eq!(energy(&game, actor), 6);
        for remaining in [3, 0] {
            activate(&mut game, virtuoso, 0);
            settle(&mut game);
            assert_eq!(energy(&game, actor), remaining);
        }
        reject(&mut game, activation(virtuoso, 0));
        for id in tokens(&game, actor, THOPTER) {
            assert_eq!(stats(&game, id), (1, 1));
            assert!(game.keywords(id).contains(Keywords::FLYING));
            assert_ne!(game.object_view(id).kinds & ARTIFACT_KIND, 0);
        }
        assert_eq!(tokens(&game, actor, THOPTER).len(), 2);
        assert!(!game.object_view(virtuoso).tapped);
    }
}

#[test]
fn hydra_places_a_counter_and_grants_hexproof_independently() {
    for prohibited in [false, true] {
        let mut game = scenario(P);
        if prohibited {
            put(&mut game, Q, "Blightbeetle", Zone::Battlefield);
        }
        let hydra = enter(&mut game, P, "Bristling Hydra");
        assert_eq!(energy(&game, P), 3);
        activate(&mut game, hydra, 0);
        settle(&mut game);
        assert_eq!(energy(&game, P), 0);
        assert_eq!(
            game.counter_count(hydra, CounterKind::PlusOne),
            u64::from(!prohibited)
        );
        assert!(game.keywords(hydra).contains(Keywords::HEXPROOF));
        reject(&mut game, activation(hydra, 0));
    }
}

#[test]
fn architect_counts_controlled_landfall_and_spends_eight_on_the_artifact_beast() {
    let mut game = scenario(P);
    let architect = enter(&mut game, P, "Architect of the Untamed");
    game.state.players[P.index()].add_player_counter(ENERGY, 7);
    reject(&mut game, activation(architect, 0));
    let land = hand(&mut game, P, "Forest");
    act(&mut game, Action::PlayLand { card: land });
    settle(&mut game);
    assert_eq!(energy(&game, P), 8);
    activate(&mut game, architect, 0);
    settle(&mut game);
    assert_eq!(energy(&game, P), 0);
    let beasts = tokens(&game, P, BEAST);
    assert_eq!(beasts.len(), 1);
    assert_eq!(stats(&game, beasts[0]), (6, 6));
    assert_ne!(game.object_view(beasts[0]).kinds & ARTIFACT_KIND, 0);
    assert!(!game.object_view(architect).tapped);
}

#[test]
fn creeping_mold_accepts_one_artifact_enchantment_or_land_and_either_seat() {
    for (target, owner) in [
        ("Darksteel Citadel", P),
        ("Glorious Anthem", Q),
        ("Forest", Q),
    ] {
        let mut game = scenario(P);
        let enemy_creature = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
        let object = put(&mut game, owner, target, Zone::Battlefield);
        let spell = hand(&mut game, P, "Creeping Mold");
        act(&mut game, Action::AnnounceCast { card: spell });
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(enemy_creature),
            },
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(object),
            },
        );
        pay(&mut game);
        settle(&mut game);
        let expected = if target == "Darksteel Citadel" {
            Zone::Battlefield
        } else {
            Zone::Graveyard
        };
        assert_eq!(game.object_view(object).zone, expected);
        assert!(game.on_battlefield(enemy_creature));
    }
}

#[test]
fn nature_s_way_grants_two_keywords_and_deals_one_way_creature_damage() {
    let mut game = scenario(P);
    let fighter = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let target = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let spell = hand(&mut game, P, "Nature's Way");
    announce(
        &mut game,
        spell,
        &[Target::Card(fighter), Target::Card(target)],
    );
    settle(&mut game);
    assert!(
        game.keywords(fighter)
            .contains(Keywords::TRAMPLE.union(Keywords::VIGILANCE))
    );
    assert_eq!(game.state.objects[target as usize].damage, 2);
    assert_eq!(game.state.objects[fighter as usize].damage, 0);
}

#[test]
fn gearsmith_returns_its_owners_artifact_land_or_creature() {
    for target in ["Darksteel Citadel", "Grizzly Bears"] {
        let mut game = scenario(P);
        let object = put(&mut game, P, target, Zone::Graveyard);
        let foe = put(&mut game, Q, target, Zone::Graveyard);
        let wrong = put(&mut game, P, "Glorious Anthem", Zone::Graveyard);
        let gearsmith = cast_from_hand(&mut game, P, "Restoration Gearsmith");
        pass_pair(&mut game);
        for other in [foe, wrong] {
            reject(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(other),
                },
            );
        }
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(object),
            },
        );
        settle(&mut game);
        assert!(game.on_battlefield(gearsmith));
        assert_eq!(game.object_view(object).zone, Zone::Hand);
    }
}

#[test]
fn hazardous_conditions_exempts_each_positive_counter_kind() {
    let mut game = scenario(P);
    let first = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    let second = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let protected = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    game.add_counter(protected, CounterKind::Stun, 1);
    cast_from_hand(&mut game, P, "Hazardous Conditions");
    settle(&mut game);
    assert_eq!(stats(&game, first), (1, 1));
    assert_eq!(stats(&game, second), (1, 1));
    assert_eq!(stats(&game, protected), (3, 3));
    let late = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    assert_eq!(stats(&game, late), (3, 3));
}

#[test]
fn commencement_prevents_combat_to_players_and_leaves_combat_to_creatures() {
    let mut game = scenario(P);
    let blocked = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let unblocked = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let blocker = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    cast_from_hand(&mut game, P, "Commencement of Festivities");
    settle(&mut game);
    let burn = hand(&mut game, P, "Shock");
    cast(&mut game, burn, Some(Target::Player(Q)));
    settle(&mut game);
    attackers(&mut game, &[blocked, unblocked]);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::Block {
            blocker,
            attacker: blocked,
        },
    );
    act(&mut game, Action::FinishBlockers);
    reach_end_combat(&mut game);
    assert_eq!(life(&game, Q), 18);
    assert_eq!(game.object_view(blocked).zone, Zone::Graveyard);
    assert_eq!(game.object_view(blocker).zone, Zone::Graveyard);
}
