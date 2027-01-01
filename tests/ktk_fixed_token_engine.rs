//! A face-down status change masks characteristics without changing token status.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;

fn soldier() -> Card {
    Card::from_name("@token/bro-soldier").unwrap()
}

fn new_soldier() -> (Game, ObjectRef) {
    let mut game = scenario(P);
    let id = game.state.objects.len() as CardId;
    game.create_tokens(P, soldier(), 1, false);
    let object = game.object_ref(id);
    assert_eq!(game.state.objects[id as usize].copy_kind, CopyKind::None);
    (game, object)
}

fn public_view(game: &Game, object: ObjectRef) -> ObjectView {
    game.try_observe(P.other())
        .unwrap()
        .objects
        .into_iter()
        .find(|view| view.reference == object)
        .unwrap()
}

fn check_mask(game: &Game, object: ObjectRef) {
    assert!(game.is_face_down(object));
    let body = &game.state.objects[object.card as usize];
    assert!(body.is_token() && !body.is_card());
    let view = public_view(game, object);
    assert!(view.is_token() && view.copy_recipe.is_none());
    let token = view.token.unwrap();
    assert_eq!((token.name, token.subtypes, token.colors), ("", "", 0));
    assert_eq!((view.power, view.toughness), (2, 2));
}

fn check_soldier(game: &Game, object: ObjectRef, zone: Zone) {
    let body = &game.state.objects[object.card as usize];
    assert_eq!(body.copy_kind, CopyKind::None);
    assert!(body.is_token() && !body.is_card());
    let view = public_view(game, object);
    assert_eq!((view.zone, view.card), (zone, soldier()));
    assert_eq!(view.token.as_ref(), soldier().token_info());
    assert!(view.copy_recipe.is_none() && view.temporary_copy.is_none());
}

fn check_departure(mut game: Game, object: ObjectRef) {
    let event = game.move_object(object.card, Zone::Graveyard);
    assert!(event.before.is_token() && !event.was_card && event.was_face_down);
    assert_eq!(event.before.token.unwrap().name, "");
    assert_ne!(event.after, object);
    check_soldier(&game, event.after, Zone::Graveyard);
    game.state_based_actions();
    assert_eq!(game.state.objects[object.card as usize].zone, Zone::Outside);
}

fn check_restoration(mut game: Game, object: ObjectRef) {
    check_mask(&game, object);
    let masked = game.snapshot();
    assert!(game.turn_manifest_face_up(object, P));
    check_soldier(&game, object, Zone::Battlefield);
    game.restore(&masked).unwrap();
    check_mask(&game, object);
    check_departure(game, object);
}

#[test]
fn fixed_token_stays_a_token_while_face_down_and_restores_on_reveal_or_departure() {
    let (mut game, object) = new_soldier();
    game.turn_permanent_face_down(object);
    check_restoration(game, object);
}

#[test]
fn fixed_token_recovers_after_a_temporary_copy_expires_while_face_down() {
    let (mut game, object) = new_soldier();
    game.apply_temporary_copy(
        object,
        CopyRecipe::new(Card::HillGiant),
        CopyDeadline::EndOfTurn,
    );
    game.turn_permanent_face_down(object);
    check_mask(&game, object);
    assert!(game.expire_temporary_copies(true));
    check_restoration(game, object);
}

#[test]
fn temporary_copy_applied_under_the_mask_remembers_the_fixed_token_kind() {
    let (mut game, object) = new_soldier();
    game.turn_permanent_face_down(object);
    game.apply_temporary_copy(
        object,
        CopyRecipe::new(Card::HillGiant),
        CopyDeadline::EndOfTurn,
    );
    check_mask(&game, object);
    let copy = game.temporary_copy_row(object).unwrap();
    assert_eq!(copy.physical_kind, CopyKind::None);
    check_departure(game.clone(), object);
    let mut expired = game.clone();
    assert!(expired.expire_temporary_copies(true));
    check_restoration(expired, object);
    assert!(game.turn_manifest_face_up(object, P));
    let visible = public_view(&game, object);
    assert!(visible.is_token());
    assert_eq!(visible.card, Card::HillGiant);
    assert!(game.expire_temporary_copies(true));
    check_soldier(&game, object, Zone::Battlefield);
}

#[test]
fn a_copy_of_a_soldier_keeps_its_separate_creation_recipe() {
    let mut game = scenario(P);
    let id = game.state.objects.len() as CardId;
    let recipe = CopyRecipe::new(soldier());
    game.stage_copy_creation(P, recipe, 1);
    game.advance_replacements(true);
    game.advance_entries();
    let object = game.object_ref(id);
    game.turn_permanent_face_down(object);
    check_mask(&game, object);
    assert!(game.turn_manifest_face_up(object, P));
    assert_eq!(game.state.objects[id as usize].copy_kind, CopyKind::Token);
    assert_eq!(public_view(&game, object).copy_recipe, Some(recipe));
}
