use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;
const TREASURE: Card = Card::from_catalogue_id(5302);

fn cast_named(game: &mut Game, player: Player, name: &str, target: Option<Target>) -> CardId {
    let id = put(game, player, name, Zone::Hand);
    cast(game, id, target);
    id
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn target(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

fn treasures(game: &Game, player: Player) -> Vec<CardId> {
    game.controlled_token_ids(player)
        .filter(|&id| game.object_view(id).card == TREASURE)
        .collect()
}

#[test]
fn marauders_doubles_own_spell_damage_to_either_side() {
    let mut game = scenario(P);
    cast_named(&mut game, P, "Angrath's Marauders", None);
    settle(&mut game);
    cast_named(&mut game, P, "Shock", Some(Target::Player(P)));
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 16);
    act(&mut game, Action::Pass);
    cast_named(&mut game, Q, "Shock", Some(Target::Player(P)));
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 14);
}

#[test]
fn bishop_counts_only_its_current_vampire_permanents() {
    for companion in [true, false] {
        let mut game = scenario(P);
        let vampire = put(&mut game, P, "Dusk Legion Zealot", Zone::Battlefield);
        put(&mut game, Q, "Dusk Legion Zealot", Zone::Battlefield);
        cast_named(&mut game, P, "Bishop of the Bloodstained", None);
        pass_pair(&mut game);
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(P),
            },
        );
        target(&mut game, Target::Player(Q));
        if !companion {
            game.move_object(vampire, Zone::Exile);
        }
        settle(&mut game);
        assert_eq!(
            game.state.players[Q.index()].life,
            if companion { 18 } else { 19 }
        );
        assert_eq!(game.state.players[P.index()].life, 20);
    }
}

#[test]
fn charging_monstrosaur_can_attack_the_turn_it_enters() {
    let mut game = scenario(P);
    let beast = cast_named(&mut game, P, "Charging Monstrosaur", None);
    settle(&mut game);
    assert!(game.state.objects[beast as usize].summoning_sick);
    let view = game.object_view(beast);
    assert!(
        view.keywords
            .contains(Keywords::HASTE.union(Keywords::TRAMPLE))
    );
    assert_eq!(stats(&game, beast), (5, 5));
    game.begin_step(Step::BeginCombat);
    game.give_priority();
    pass_pair(&mut game);
    act(&mut game, Action::Attack { card: beast });
    act(&mut game, Action::FinishAttackers);
    assert!(
        game.state
            .attackers
            .iter()
            .any(|attacker| attacker.card == beast)
    );
}

#[test]
fn nourishment_gains_three_after_its_damage() {
    let mut game = scenario(P);
    cast_named(&mut game, P, "Dark Nourishment", Some(Target::Player(Q)));
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 23);
    assert_eq!(game.state.players[Q.index()].life, 17);
}

#[test]
fn ravager_rounds_up_each_players_separate_loss() {
    let mut game = scenario(P);
    game.state.players[Q.index()].life = 10;
    let ravager = cast_named(&mut game, P, "Dire Fleet Ravager", None);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 13);
    assert_eq!(game.state.players[Q.index()].life, 6);
    assert!(
        game.keywords(ravager)
            .contains(Keywords::MENACE.union(Keywords::DEATHTOUCH))
    );
}

#[test]
fn ferocidon_hits_the_other_entrant_controller_and_stops_life_gain() {
    let mut game = scenario(P);
    let ferocidon = cast_named(&mut game, P, "Rampaging Ferocidon", None);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 20);
    assert!(game.keywords(ferocidon).contains(Keywords::MENACE));
    act(&mut game, Action::Pass);
    cast_named(&mut game, Q, "Brineborn Cutthroat", None);
    settle(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 19);
    assert_eq!(game.state.players[P.index()].life, 20);
    cast_named(&mut game, P, "Healer of the Glade", None);
    pass_pair(&mut game);
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. })
        });
    }
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 19);
    game.move_object(ferocidon, Zone::Exile);
    cast_named(&mut game, P, "Healer of the Glade", None);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 22);
}

#[test]
fn lethal_damage_to_hatchling_makes_one_green_trampling_dinosaur() {
    let mut game = scenario(P);
    let hatchling = cast_named(&mut game, P, "Raptor Hatchling", None);
    settle(&mut game);
    assert_eq!(game.controlled_token_ids(P).count(), 0);
    cast_named(&mut game, P, "Shock", Some(Target::Card(hatchling)));
    settle(&mut game);
    assert_eq!(game.object_view(hatchling).zone, Zone::Graveyard);
    let tokens: Vec<_> = game.controlled_token_ids(P).collect();
    let [token] = tokens[..] else {
        panic!("one Dinosaur")
    };
    let view = game.object_view(token);
    assert!(view.has_subtype("Dinosaur"));
    assert!(view.keywords.contains(Keywords::TRAMPLE));
    assert_eq!(stats(&game, token), (3, 3));
    assert_eq!(view.colors, 16);
}

#[test]
fn rowdy_crew_counts_shared_types_of_the_actual_random_discards() {
    for (names, counters) in [
        (["Forest", "Shock", "Grizzly Bears"], 0),
        (["Forest", "Island", "Mountain"], 2),
    ] {
        let mut game = scenario(P);
        let top = names.map(|name| put(&mut game, P, name, Zone::Library));
        let crew = cast_named(&mut game, P, "Rowdy Crew", None);
        settle(&mut game);
        assert_eq!(
            top.iter()
                .filter(|&&id| game.object_view(id).zone == Zone::Hand)
                .count(),
            1
        );
        assert_eq!(
            top.iter()
                .filter(|&&id| game.object_view(id).zone == Zone::Graveyard)
                .count(),
            2
        );
        assert_eq!(game.counter_count(crew, CounterKind::PlusOne), counters);
        assert!(game.keywords(crew).contains(Keywords::TRAMPLE));
    }
}

#[test]
fn star_destroys_its_land_and_sweeps_creatures_and_walkers() {
    let mut game = scenario(P);
    let land = put(&mut game, P, "Forest", Zone::Battlefield);
    let spare = put(&mut game, Q, "Mountain", Zone::Battlefield);
    let own = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let opposing = put(&mut game, Q, "Colossal Dreadmaw", Zone::Battlefield);
    let walker = put(
        &mut game,
        Q,
        "Chandra, Novice Pyromancer",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 5);
    cast_named(&mut game, P, "Star of Extinction", Some(Target::Card(land)));
    settle(&mut game);
    for id in [land, own, opposing, walker] {
        assert_eq!(game.object_view(id).zone, Zone::Graveyard);
    }
    assert_eq!(game.object_view(spare).zone, Zone::Battlefield);
    assert_eq!(game.state.players[P.index()].life, 20);
    assert_eq!(game.state.players[Q.index()].life, 20);
}

#[test]
fn contempt_exiles_a_planeswalker_and_gains_fixed_life() {
    let mut game = scenario(P);
    let walker = put(
        &mut game,
        Q,
        "Chandra, Novice Pyromancer",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 5);
    cast_named(
        &mut game,
        P,
        "Vraska's Contempt",
        Some(Target::Card(walker)),
    );
    settle(&mut game);
    assert_eq!(game.object_view(walker).zone, Zone::Exile);
    assert_eq!(game.state.players[P.index()].life, 22);
}

#[test]
fn walk_the_plank_rejects_current_merfolk_and_destroys_other_creatures() {
    let mut game = scenario(P);
    let frog = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let merfolk = put(&mut game, Q, "Merfolk Mistbinder", Zone::Battlefield);
    let spell = put(&mut game, P, "Walk the Plank", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(merfolk),
        },
    );
    target(&mut game, Target::Card(frog));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(frog).zone, Zone::Graveyard);
    assert_eq!(game.object_view(merfolk).zone, Zone::Battlefield);
}

#[test]
fn scoundrels_lets_the_chosen_opponent_create_two_treasures_on_death() {
    let mut game = scenario(P);
    let pirate = cast_named(&mut game, P, "Wanted Scoundrels", None);
    settle(&mut game);
    cast_named(&mut game, P, "Murder", Some(Target::Card(pirate)));
    pass_pair(&mut game);
    target(&mut game, Target::Player(Q));
    settle(&mut game);
    assert!(treasures(&game, P).is_empty());
    let opponent = treasures(&game, Q);
    assert_eq!(opponent.len(), 2);
    assert!(opponent.into_iter().all(|id| !game.object_view(id).tapped));
}

#[test]
fn wily_goblin_creates_an_untapped_spendable_treasure() {
    let mut game = scenario(P);
    let goblin = cast_named(&mut game, P, "Wily Goblin", None);
    settle(&mut game);
    assert_eq!(stats(&game, goblin), (1, 1));
    let [treasure] = treasures(&game, P)[..] else {
        panic!("one Treasure")
    };
    assert!(!game.object_view(treasure).tapped);
    let old = game.state.players[P.index()].mana[2];
    choose(&mut game, |action| {
        matches!(action, Action::ActivateMana { card, production, .. } | Action::AnnounceMana { card, production, .. }
            if *card == treasure && *production == [0, 0, 1, 0, 0, 0])
    });
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    assert_eq!(game.state.players[P.index()].mana[2], old + 1);
    assert!(treasures(&game, P).is_empty());
}
