//! Played Rivals black and red entry, card-selection, and life effects.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;
const TREASURE: Card = Card::from_catalogue_id(5302);

fn cast_named(game: &mut Game, name: &str, target: Option<Target>) -> CardId {
    let card = put(game, P, name, Zone::Hand);
    cast(game, card, target);
    card
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn treasures(game: &Game) -> Vec<CardId> {
    game.state
        .objects
        .iter()
        .enumerate()
        .filter(|(_, object)| object.card == TREASURE && object.zone == Zone::Battlefield)
        .map(|(index, _)| index as CardId)
        .collect()
}

#[test]
fn arterial_flow_discards_then_checks_live_vampires() {
    for has_vampire in [true, false] {
        let mut game = scenario(P);
        let vampire = put(&mut game, P, "Dusk Legion Zealot", Zone::Battlefield);
        let kept = put(&mut game, Q, "Bear Cub", Zone::Hand);
        let discarded = put(&mut game, Q, "Forest", Zone::Hand);
        let second = put(&mut game, Q, "Mountain", Zone::Hand);
        cast_named(&mut game, "Arterial Flow", None);
        if !has_vampire {
            game.move_object(vampire, Zone::Exile);
        }
        pass_pair(&mut game);
        assert_eq!(game.actor(), Some(Q));
        assert_eq!(game.state.players[P.index()].life, 20);
        act(&mut game, Action::Discard { card: discarded });
        act(&mut game, Action::Discard { card: second });
        settle(&mut game);
        assert_eq!(game.object_view(kept).zone, Zone::Hand);
        assert_eq!(game.object_view(discarded).zone, Zone::Graveyard);
        assert_eq!(game.object_view(second).zone, Zone::Graveyard);
        let amount = if has_vampire { 2 } else { 0 };
        assert_eq!(game.state.players[P.index()].life, 20 + amount);
        assert_eq!(game.state.players[Q.index()].life, 20 - amount);
    }
}

#[test]
fn brazen_freebooter_leaves_a_spendable_treasure() {
    let mut game = scenario(P);
    let creature = cast_named(&mut game, "Brazen Freebooter", None);
    settle(&mut game);
    assert_eq!(stats(&game, creature), (3, 3));
    let tokens = treasures(&game);
    assert_eq!(tokens.len(), 1);
    let treasure = tokens[0];
    let old_black = game.state.players[P.index()].mana[2];
    choose(&mut game, |action| {
        matches!(action, Action::ActivateMana { card, production, .. } | Action::AnnounceMana { card, production, .. }
            if *card == treasure && *production == [0, 0, 1, 0, 0, 0])
    });
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    assert_eq!(game.state.players[P.index()].mana[2], old_black + 1);
    assert!(treasures(&game).is_empty());
}

#[test]
fn rix_vanilla_body_and_printed_combat_keywords() {
    for (name, expected, keyword) in [
        ("Canal Monitor", (5, 3), Keywords::NONE),
        ("Vampire Champion", (3, 3), Keywords::DEATHTOUCH),
        ("Vampire Revenant", (3, 1), Keywords::FLYING),
    ] {
        let mut game = scenario(P);
        let card = cast_named(&mut game, name, None);
        settle(&mut game);
        let view = game.object_view(card);
        assert_eq!(view.zone, Zone::Battlefield);
        assert_eq!(stats(&game, card), expected);
        assert_eq!(view.keywords, keyword);
        assert!(view.has_subtype(if keyword == Keywords::NONE {
            "Lizard"
        } else {
            "Vampire"
        }));
    }
}

#[test]
fn champion_of_dusk_samples_vampires_when_the_trigger_resolves() {
    let mut game = scenario(P);
    put(&mut game, P, "Dusk Legion Zealot", Zone::Battlefield);
    put(&mut game, Q, "Dusk Legion Zealot", Zone::Battlefield);
    let champion = cast_named(&mut game, "Champion of Dusk", None);
    pass_pair(&mut game);
    assert_eq!(game.object_view(champion).zone, Zone::Battlefield);
    let mut removed = game.clone();
    removed.move_object(champion, Zone::Exile);
    settle(&mut game);
    settle(&mut removed);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 2);
    assert_eq!(removed.state.players[P.index()].cards_drawn_this_turn, 1);
    assert_eq!(game.state.players[P.index()].life, 18);
    assert_eq!(removed.state.players[P.index()].life, 19);
}

#[test]
fn dark_inquiry_publicly_reveals_and_forces_a_nonland_selection() {
    let mut game = scenario(P);
    let forest = put(&mut game, Q, "Forest", Zone::Hand);
    let creature = put(&mut game, Q, "Bear Cub", Zone::Hand);
    cast_named(&mut game, "Dark Inquiry", Some(Target::Player(Q)));
    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(P));
    assert!(matches!(
        game.state.pending,
        Pending::RevealedDiscard { victim: Q, .. }
    ));
    let land = game.object_ref(forest);
    reject(&mut game, Action::ChooseRevealedDiscard { object: land });
    let opponent_card = game.object_ref(creature);
    act(
        &mut game,
        Action::ChooseRevealedDiscard {
            object: opponent_card,
        },
    );
    settle(&mut game);
    assert_eq!(game.object_view(forest).zone, Zone::Hand);
    assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
}

#[test]
fn dusk_charger_counts_the_tenth_permanent_and_keeps_the_blessing() {
    let mut game = scenario(P);
    let lands: Vec<_> = (0..9)
        .map(|_| put(&mut game, P, "Forest", Zone::Battlefield))
        .collect();
    assert!(!game.observe(P).players[P.index()].citys_blessing);
    let charger = cast_named(&mut game, "Dusk Charger", None);
    settle(&mut game);
    assert!(game.observe(Q).players[P.index()].citys_blessing);
    assert_eq!(stats(&game, charger), (5, 5));
    game.move_object(lands[0], Zone::Exile);
    assert_eq!(stats(&game, charger), (5, 5));
    assert!(!game.observe(Q).players[Q.index()].citys_blessing);
}

#[test]
fn dusk_legion_zealot_draws_and_loses_one_on_actual_entry() {
    let mut game = scenario(P);
    let top = *game.state.players[P.index()].library.last().unwrap();
    cast_named(&mut game, "Dusk Legion Zealot", None);
    settle(&mut game);
    assert_eq!(game.object_view(top).zone, Zone::Hand);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
    assert_eq!(game.state.players[P.index()].life, 19);
}

#[test]
fn fathom_fleet_boarder_checks_for_another_controlled_pirate_on_resolution() {
    let mut game = scenario(P);
    let own_pirate = put(&mut game, P, "Brazen Freebooter", Zone::Battlefield);
    put(&mut game, Q, "Brazen Freebooter", Zone::Battlefield);
    cast_named(&mut game, "Fathom Fleet Boarder", None);
    pass_pair(&mut game);
    let mut departed = game.clone();
    departed.move_object(own_pirate, Zone::Exile);
    settle(&mut game);
    settle(&mut departed);
    assert_eq!(game.state.players[P.index()].life, 20);
    assert_eq!(departed.state.players[P.index()].life, 18);
}

#[test]
fn gruesome_fate_counts_own_creatures_and_tokens_at_resolution() {
    let mut game = scenario(P);
    let former = put(&mut game, P, "Canal Monitor", Zone::Battlefield);
    put(&mut game, P, "Bear Cub", Zone::Battlefield);
    put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    put(&mut game, P, "Forest", Zone::Battlefield);
    game.create_tokens(P, Card::from_catalogue_id(10915), 1, false);
    settle(&mut game);
    cast_named(&mut game, "Gruesome Fate", None);
    game.move_object(former, Zone::Exile);
    settle(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 18);
    assert_eq!(game.state.players[P.index()].life, 20);
}

#[test]
fn impale_and_chupacabra_differ_on_allegiance() {
    let mut game = scenario(P);
    let own = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let other_foe = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    cast_named(&mut game, "Ravenous Chupacabra", None);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(own),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    settle(&mut game);
    assert_eq!(game.object_view(enemy).zone, Zone::Graveyard);
    assert_eq!(game.object_view(other_foe).zone, Zone::Battlefield);
    cast_named(&mut game, "Impale", Some(Target::Card(own)));
    settle(&mut game);
    assert_eq!(game.object_view(own).zone, Zone::Graveyard);
}

#[test]
fn pitiless_plunderer_sees_other_creatures_dying_in_its_own_batch() {
    let mut game = scenario(P);
    put(&mut game, P, "Pitiless Plunderer", Zone::Battlefield);
    put(&mut game, P, "Bear Cub", Zone::Battlefield);
    put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    game.create_tokens(P, Card::from_catalogue_id(10915), 1, false);
    settle(&mut game);
    cast_named(&mut game, "Planar Cleansing", None);
    pass_pair(&mut game);
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. })
        });
    }
    settle(&mut game);
    assert_eq!(treasures(&game).len(), 2);
}

#[test]
fn reaver_ambush_checks_signed_live_power_again_on_resolution() {
    for increased in [false, true] {
        let mut game = scenario(P);
        let target = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
        cast_named(&mut game, "Reaver Ambush", Some(Target::Card(target)));
        if increased {
            game.state.objects[target as usize].growth.power += 1;
        }
        settle(&mut game);
        assert_eq!(
            game.object_view(target).zone,
            if increased {
                Zone::Battlefield
            } else {
                Zone::Exile
            }
        );
    }
}

#[test]
fn recover_returns_only_own_creature_and_draws() {
    let mut game = scenario(P);
    let recovered = put(&mut game, P, "Canal Monitor", Zone::Graveyard);
    let opposing = put(&mut game, Q, "Bear Cub", Zone::Graveyard);
    let top = *game.state.players[P.index()].library.last().unwrap();
    cast_named(&mut game, "Recover", Some(Target::Card(recovered)));
    settle(&mut game);
    assert_eq!(game.object_view(recovered).zone, Zone::Hand);
    assert_eq!(game.object_view(top).zone, Zone::Hand);
    assert_eq!(game.object_view(opposing).zone, Zone::Graveyard);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
}
