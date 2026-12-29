//! Played Rivals combat, damage events, and selective graveyard return.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const PLAYER: Player = Player::P0;

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn reach(game: &mut Game, action: &Action) {
    for _ in 0..16 {
        if game.legal_actions().contains(action) {
            return;
        }
        choose(game, |candidate| {
            matches!(candidate, Action::Pass | Action::PutTrigger { .. })
        });
    }
    panic!("could not reach {action:?}");
}

fn attackers(game: &mut Game) {
    game.begin_step(Step::BeginCombat);
    game.give_priority();
    for _ in 0..12 {
        if game.state.pending == Pending::Attackers {
            return;
        }
        act(game, Action::Pass);
    }
    panic!("combat did not reach attacker declarations");
}

fn blockers(game: &mut Game, attacker: CardId) {
    attackers(game);
    act(game, Action::Attack { card: attacker });
    act(game, Action::FinishAttackers);
    for _ in 0..12 {
        if game.state.pending == Pending::Blockers {
            return;
        }
        act(game, Action::Pass);
    }
    panic!("combat did not reach blocker declarations");
}

#[test]
fn cacophodon_can_untap_an_opposing_land_after_damage() {
    let opponent = PLAYER.other();
    let mut game = scenario(PLAYER);
    let dinosaur = put(&mut game, PLAYER, "Cacophodon", Zone::Hand);
    let land = put(&mut game, opponent, "Forest", Zone::Battlefield);
    let shock = put(&mut game, opponent, "Shock", Zone::Hand);
    cast(&mut game, dinosaur, None);
    settle(&mut game);
    act(&mut game, Action::Pass);
    act(&mut game, Action::TapMana { card: land });
    assert!(game.object_view(land).tapped);
    cast(&mut game, shock, Some(Target::Card(dinosaur)));
    let untap = target(land);
    reach(&mut game, &untap);
    act(&mut game, untap);
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    settle(&mut game);
    assert_eq!(game.object_view(dinosaur).damage, 2);
    assert!(!game.object_view(land).tapped);
}

#[test]
fn giltgrove_stalker_checks_each_blockers_current_power() {
    let mut game = scenario(PLAYER);
    let stalker = put(&mut game, PLAYER, "Giltgrove Stalker", Zone::Battlefield);
    let small = put(&mut game, PLAYER.other(), "Bear Cub", Zone::Battlefield);
    let large = put(&mut game, PLAYER.other(), "Hill Giant", Zone::Battlefield);
    let growth = put(&mut game, PLAYER.other(), "Giant Growth", Zone::Hand);
    let block = |blocker| Action::Block {
        blocker,
        attacker: stalker,
    };
    let mut pumped = game.clone();
    act(&mut pumped, Action::Pass);
    cast(&mut pumped, growth, Some(Target::Card(small)));
    settle(&mut pumped);
    blockers(&mut pumped, stalker);
    act(&mut pumped, block(small));

    blockers(&mut game, stalker);
    reject(&mut game, block(small));
    act(&mut game, block(large));
}

#[test]
fn hardy_veteran_has_two_extra_toughness_only_on_your_turn() {
    let mut game = scenario(PLAYER);
    let veteran = put(&mut game, PLAYER, "Hardy Veteran", Zone::Hand);
    cast(&mut game, veteran, None);
    settle(&mut game);
    assert_eq!(stats(&game, veteran), (2, 4));
    for _ in 0..40 {
        if game.state.active == PLAYER.other() {
            break;
        }
        choose(&mut game, |action| {
            matches!(
                action,
                Action::Pass | Action::FinishAttackers | Action::FinishBlockers
            )
        });
    }
    assert_eq!(game.state.active, PLAYER.other());
    assert_eq!(stats(&game, veteran), (2, 2));
}

#[test]
fn hunt_the_weak_uses_the_counter_in_the_fight() {
    let mut game = scenario(PLAYER);
    let ours = put(&mut game, PLAYER, "Bear Cub", Zone::Battlefield);
    let enemy = put(
        &mut game,
        PLAYER.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let fight = put(&mut game, PLAYER, "Hunt the Weak", Zone::Hand);
    let bounce = put(&mut game, PLAYER.other(), "Unsummon", Zone::Hand);
    announce(&mut game, fight, &[Target::Card(ours), Target::Card(enemy)]);
    let mut escaped = game.clone();
    act(&mut escaped, Action::Pass);
    cast(&mut escaped, bounce, Some(Target::Card(enemy)));
    settle(&mut escaped);
    assert_eq!(escaped.object_view(enemy).zone, Zone::Hand);
    assert_eq!(stats(&escaped, ours), (3, 3));
    assert_eq!(escaped.object_view(ours).damage, 0);

    settle(&mut game);
    assert_eq!(game.object_view(enemy).zone, Zone::Graveyard);
    assert_eq!(stats(&game, ours), (3, 3));
    assert_eq!(game.object_view(ours).damage, 2);
}

#[test]
fn overgrown_armasaur_makes_one_saproling_even_after_lethal_damage() {
    let mut game = scenario(PLAYER);
    let dinosaur = put(&mut game, PLAYER, "Overgrown Armasaur", Zone::Battlefield);
    let lethal = put(&mut game, PLAYER, "Command the Storm", Zone::Hand);
    cast(&mut game, lethal, Some(Target::Card(dinosaur)));
    settle(&mut game);
    assert_eq!(game.object_view(dinosaur).zone, Zone::Graveyard);
    let saprolings: Vec<_> = game
        .observe(PLAYER)
        .objects
        .into_iter()
        .filter(|object| {
            object.zone == Zone::Battlefield && object.is_token() && object.has_subtype("Saproling")
        })
        .collect();
    assert_eq!(saprolings.len(), 1);
    assert_eq!(saprolings[0].card, Card::from_catalogue_id(6979));
    assert_eq!(saprolings[0].colors, 1 << 4);
    assert_eq!(stats(&game, saprolings[0].id), (1, 1));
}

fn polyraptor_copy(game: &Game) -> CardId {
    let copies: Vec<_> = game
        .observe(PLAYER)
        .objects
        .into_iter()
        .filter(|object| {
            object.zone == Zone::Battlefield && object.is_token() && object.has_subtype("Dinosaur")
        })
        .map(|object| object.id)
        .collect();
    assert_eq!(copies.len(), 1);
    copies[0]
}

#[test]
fn polyraptor_copies_its_printed_characteristics_and_the_copy_has_enrage() {
    let mut game = scenario(PLAYER);
    let dinosaur = put(&mut game, PLAYER, "Polyraptor", Zone::Battlefield);
    let first = put(&mut game, PLAYER, "Command the Storm", Zone::Hand);
    let second = put(&mut game, PLAYER, "Command the Storm", Zone::Hand);
    game.add_counter(dinosaur, CounterKind::PlusOne, 1);
    cast(&mut game, first, Some(Target::Card(dinosaur)));
    settle(&mut game);
    assert_eq!(game.object_view(dinosaur).damage, 5);
    let copy = polyraptor_copy(&game);
    assert_eq!(stats(&game, copy), (5, 5));
    assert_eq!(game.object_view(copy).damage, 0);
    assert_eq!(game.counter_count(copy, CounterKind::PlusOne), 0);

    let old_copy = game.object_ref(copy);
    cast(&mut game, second, Some(Target::Card(copy)));
    settle(&mut game);
    let replacement = polyraptor_copy(&game);
    assert_ne!(game.object_ref(replacement), old_copy);
    assert_eq!(stats(&game, replacement), (5, 5));
    assert_eq!(game.object_view(replacement).colors, 1 << 4);
}

#[test]
fn world_shaper_mills_on_attack_and_returns_only_its_graveyard_lands_tapped() {
    let mut game = scenario(PLAYER);
    let shaper = put(&mut game, PLAYER, "World Shaper", Zone::Battlefield);
    let opposing = put(&mut game, PLAYER.other(), "Forest", Zone::Graveyard);
    let nonland = put(&mut game, PLAYER, "Shock", Zone::Library);
    let first_land = put(&mut game, PLAYER, "Forest", Zone::Library);
    let second_land = put(&mut game, PLAYER, "Evolving Wilds", Zone::Library);
    let destroy = put(&mut game, PLAYER, "Murder", Zone::Hand);
    attackers(&mut game);
    act(&mut game, Action::Attack { card: shaper });
    act(&mut game, Action::FinishAttackers);
    let mut short = game.clone();
    while short.library_card_count(PLAYER) > 2 {
        let id = *short.state.players[PLAYER.index()].library.last().unwrap();
        short.move_object(id, Zone::Exile);
    }
    settle(&mut short);
    assert_eq!(short.library_card_count(PLAYER), 2);

    let yes = Action::ChooseOptional { accept: true };
    reach(&mut game, &yes);
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    settle(&mut decline);
    assert_eq!(decline.object_view(second_land).zone, Zone::Library);
    act(&mut game, yes);
    settle(&mut game);
    for card in [first_land, second_land, nonland] {
        assert_eq!(game.object_view(card).zone, Zone::Graveyard);
    }

    if game.actor() != Some(PLAYER) {
        act(&mut game, Action::Pass);
    }
    assert_eq!(game.actor(), Some(PLAYER));
    game.state.players[PLAYER.index()].mana = [0, 0, 2, 0, 0, 1];
    cast(&mut game, destroy, Some(Target::Card(shaper)));
    settle(&mut game);
    assert_eq!(game.object_view(shaper).zone, Zone::Graveyard);
    for land in [first_land, second_land] {
        let object = game.object_view(land);
        assert_eq!(object.zone, Zone::Battlefield);
        assert!(object.tapped);
    }
    assert_eq!(game.object_view(opposing).zone, Zone::Graveyard);
    assert_eq!(game.object_view(nonland).zone, Zone::Graveyard);
}
