//! Played proofs for the seven canonical Rivals black and red reprints.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn cast_named(game: &mut Game, name: &str, target: Option<Target>) -> CardId {
    let card = put(game, P, name, Zone::Hand);
    cast(game, card, target);
    card
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn attack(game: &mut Game, card: CardId) {
    game.state.objects[card as usize].summoning_sick = false;
    game.begin_step(Step::BeginCombat);
    game.give_priority();
    pass_pair(game);
    act(game, Action::Attack { card });
    act(game, Action::FinishAttackers);
}

#[test]
fn bombard_and_moment_of_craving_keep_their_existing_target_and_resolution_rules() {
    let mut game = scenario(P);
    let first = put(&mut game, Q, "Orazca Raptor", Zone::Battlefield);
    let second = put(&mut game, Q, "Canal Monitor", Zone::Battlefield);
    let spell = put(&mut game, P, "Bombard", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(first),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(first).zone, Zone::Graveyard);

    cast_named(&mut game, "Moment of Craving", Some(Target::Card(second)));
    let mut stale = game.clone();
    stale.move_object(second, Zone::Exile);
    settle(&mut stale);
    settle(&mut game);
    assert_eq!(stats(&game, second), (3, 1));
    assert_eq!(game.state.players[P.index()].life, 22);
    assert_eq!(stale.state.players[P.index()].life, 20);
}

#[test]
fn brasss_bounty_reuses_the_current_lands_and_treasure_recipe() {
    let mut game = scenario(P);
    for _ in 0..3 {
        put(&mut game, P, "Forest", Zone::Battlefield);
    }
    put(&mut game, P, "Colossus Hammer", Zone::Battlefield);
    put(&mut game, Q, "Forest", Zone::Battlefield);
    cast_named(&mut game, "Brass's Bounty", None);
    settle(&mut game);
    let tokens: Vec<_> = game.controlled_token_ids(P).collect();
    assert_eq!(tokens.len(), 3);
    assert!(tokens.into_iter().all(|id| {
        let view = game.object_view(id);
        view.card == Card::from_catalogue_id(5302) && !view.tapped && view.has_subtype("Treasure")
    }));
}

#[test]
fn etali_primal_storm_uses_the_two_original_tops_in_the_attack_trigger() {
    let mut game = scenario(P);
    let our_top = put(&mut game, P, "Bear Cub", Zone::Library);
    let foreign_top = put(&mut game, Q, "Forest", Zone::Library);
    let etali = cast_named(&mut game, "Etali, Primal Storm", None);
    settle(&mut game);
    assert_eq!(game.object_view(our_top).zone, Zone::Library);
    assert_eq!(game.object_view(foreign_top).zone, Zone::Library);
    attack(&mut game, etali);
    pass_pair(&mut game);
    assert_eq!(game.object_view(our_top).zone, Zone::Exile);
    assert_eq!(game.object_view(foreign_top).zone, Zone::Exile);
    let land = game.object_ref(foreign_top);
    reject(
        &mut game,
        Action::CastExiledDuringResolution {
            object: land,
            face: CastFace::Normal,
        },
    );
    let creature = game.object_ref(our_top);
    act(
        &mut game,
        Action::CastExiledDuringResolution {
            object: creature,
            face: CastFace::Normal,
        },
    );
    pay(&mut game);
    if game
        .legal_actions()
        .contains(&Action::FinishResolutionCasts)
    {
        act(&mut game, Action::FinishResolutionCasts);
    }
    settle(&mut game);
    assert_eq!(game.object_view(our_top).zone, Zone::Battlefield);
    assert_eq!(game.object_view(foreign_top).zone, Zone::Exile);
}

#[test]
fn fanatical_firebrand_can_pay_tap_and_sacrifice_on_the_turn_it_enters() {
    let mut game = scenario(P);
    let firebrand = cast_named(&mut game, "Fanatical Firebrand", None);
    settle(&mut game);
    assert!(game.keywords(firebrand).contains(Keywords::HASTE));
    act(
        &mut game,
        Action::AnnounceActivate {
            card: firebrand,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    assert_eq!(game.object_view(firebrand).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 19);
}

#[test]
fn grasping_scoundrel_and_swab_goblin_keep_their_combat_characteristics() {
    let mut game = scenario(P);
    let goblin = cast_named(&mut game, "Swab Goblin", None);
    settle(&mut game);
    assert_eq!(stats(&game, goblin), (2, 2));
    let view = game.object_view(goblin);
    assert!(view.has_subtype("Pirate") && view.has_subtype("Goblin"));
    assert_eq!(view.keywords, Keywords::NONE);
    let scoundrel = cast_named(&mut game, "Grasping Scoundrel", None);
    settle(&mut game);
    assert_eq!(stats(&game, scoundrel), (1, 1));
    attack(&mut game, scoundrel);
    assert_eq!(stats(&game, scoundrel), (2, 1));
    let exact = game.object_ref(scoundrel);
    game.remove_from_combat(scoundrel, exact);
    assert_eq!(stats(&game, scoundrel), (1, 1));
}
