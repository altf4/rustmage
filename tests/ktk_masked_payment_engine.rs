//! A virtual sacrifice must preserve exactly the object a live zone change creates.
use crate::support::*;
use rustmage_core::{
    cards::*,
    engine::{
        ability_world::CharacteristicWorld,
        characteristic_query::CharacteristicQuery,
        funding::{FundingGoal, FundingState},
        *,
    },
};

pub(super) fn compare_sacrifice(
    game: &Game,
    token: ObjectRef,
    original: Card,
    recipe: Option<CopyRecipe>,
) {
    let before = game.snapshot();
    let was_token = game.object_view(token.card).is_token();
    let world = FundingState::from_game(
        game,
        &FundingGoal {
            actor: Player::P0,
            required: [0; 6],
            generic: 0,
            reserve: None,
            source: None,
        },
    );
    let id = token.card;
    assert!(world.face_down(id));
    assert!(world.stored_recipe(id).is_none());
    assert!(
        world.cost_departures(&[token], Zone::Graveyard, &mut |next| {
            assert_eq!(next.object(id).zone, Zone::Graveyard);
            assert_eq!(next.object(id).card, original);
            assert_eq!(next.reference(id).generation, token.generation + 1);
            assert!(!next.face_down(id));
            assert_eq!(next.stored_recipe(id), recipe);
            assert_eq!(next.object(id).is_copy_token(), recipe.is_some());
            assert!(next.object(id).is_token());
            assert_eq!(next.creatures_died(), 1);
            assert_eq!(next.nontoken_creatures_died(), u64::from(!was_token));
            let projected = CharacteristicQuery::in_world(next).object_view(id);
            let mut live = game.clone();
            let moved = live.move_object(id, Zone::Graveyard);
            assert_eq!(live.object_ref(id), next.reference(id));
            if was_token {
                assert_eq!(moved.after, next.reference(id));
            } else {
                // The receipt follows the surviving physical mutator.
                let top = game.observe(Player::P0).merged_permanents[0].components[0].object;
                assert_eq!(moved.after, next.reference(top.card));
                assert_eq!(live.object_ref(top.card), moved.after);
            }
            assert_eq!(moved.before.is_token(), was_token);
            assert_eq!(moved.before.name, "");
            assert_eq!(live.object_view(id).card, original);
            let committed = live.object_view(id);
            assert_eq!(projected.token, committed.token);
            assert_eq!(projected.name, committed.name);
            assert_eq!(projected.copy_recipe, committed.copy_recipe);
            assert!(
                !next.cost_departures(&[token], Zone::Exile, &mut |_| panic!("stale sacrifice"))
            );
            true
        })
    );
    assert_eq!(game.snapshot(), before);
}

#[test]
fn projected_masked_copy_token_keeps_creation_overrides_after_temporary_copy_expires() {
    let mut game = scenario(Player::P0);
    let id = game.state.objects.len() as CardId;
    let mut base = CopyRecipe::new(Card::GrizzlyBears);
    base.overrides = Some(CopyOverrides {
        name: Some("Forest Guardian"),
        ..CopyOverrides::NONE
    });
    game.stage_copy_creation(Player::P0, base, 1);
    game.advance_replacements(true);
    game.advance_entries();
    let token = game.object_ref(id);
    game.apply_temporary_copy(
        token,
        CopyRecipe::new(Card::HillGiant),
        CopyDeadline::EndOfTurn,
    );
    game.turn_permanent_face_down(token);
    compare_sacrifice(&game, token, Card::GrizzlyBears, Some(base));
    assert!(game.expire_temporary_copies(true));
    compare_sacrifice(&game, token, Card::GrizzlyBears, Some(base));
}

#[test]
fn projected_masked_fixed_token_returns_to_its_native_identity_on_departure() {
    let mut game = scenario(Player::P0);
    let id = game.state.objects.len() as CardId;
    game.create_tokens(Player::P0, Card::DrakeToken, 1, false);
    let token = game.object_ref(id);
    game.apply_temporary_copy(
        token,
        CopyRecipe::new(Card::HillGiant),
        CopyDeadline::EndOfTurn,
    );
    game.turn_permanent_face_down(token);
    assert!(game.expire_temporary_copies(true));
    compare_sacrifice(&game, token, Card::DrakeToken, None);
}
