use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const OFFER: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::CastHandOrGraveyardFree {
                spell_kinds: 4 | 8,
                maximum_casts: 2,
                total_mana_value: 6,
                exile_on_graveyard: true,
            },
            Instruction::ExileResolvingSpell,
        ],
    ),
    ..CardRules::EMPTY
};

fn offer(game: &mut Game, source: CardId) {
    cast(game, source, None);
    act(game, Action::Pass);
    act(game, Action::Pass);
    assert!(matches!(
        game.state.pending,
        Pending::ResolutionCasts { .. }
    ));
}

fn child(game: &Game, id: CardId, face: CastFace) -> Action {
    let object = game.object_ref(id);
    if game.object_view(id).zone == Zone::Hand {
        Action::CastFreeDuringResolution { object, face }
    } else {
        Action::CastExiledDuringResolution { object, face }
    }
}

fn pay_child(game: &mut Game) {
    if game.state.announcing.is_some() {
        pay(game);
    }
}

#[test]
fn free_spells_share_the_budget_and_can_counter_each_other_before_either_resolves() {
    let _fixture = fixture_rules::activate(&[(Card::Divination, &OFFER)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let source = put(&mut game, player, "Divination", Zone::Hand);
        let study = put(&mut game, player, "Quick Study", Zone::Hand);
        let cancel = put(&mut game, player, "Cancel", Zone::Graveyard);
        let split = put(&mut game, player, "Cease // Desist", Zone::Graveyard);
        let creature = put(&mut game, player, "Grizzly Bears", Zone::Hand);
        let foreign = put(&mut game, player.other(), "Quick Study", Zone::Graveyard);
        let spare = put(&mut game, player, "Shock", Zone::Hand);
        offer(&mut game, source);
        let start = game.snapshot();
        let actor_offer = game.observe(player).resolution_free_casts.unwrap();
        assert_eq!(actor_offer.additional_origin, Some(Zone::Graveyard));
        assert_eq!(
            (
                actor_offer.casts_remaining,
                actor_offer.remaining_mana_value
            ),
            (Some(2), Some(6))
        );
        assert!(game.observe(player.other()).resolution_free_casts.is_none());
        for invalid in [creature, foreign, source] {
            let invalid = child(&game, invalid, CastFace::Normal);
            reject(&mut game, invalid);
        }
        assert!(
            game.legal_actions()
                .contains(&child(&game, split, CastFace::SplitRight))
        );
        act(&mut game, Action::FinishResolutionCasts);
        assert_eq!(game.object_view(source).zone, Zone::Exile);
        assert_eq!(game.object_view(study).zone, Zone::Hand);
        game.restore(&start).unwrap();
        game.state.players[player.index()].mana = [0; 6];

        let first = child(&game, study, CastFace::Normal);
        let revision = game.revision();
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == first)
            .unwrap();
        let mut sibling = game.clone();
        act(&mut game, first);
        sibling.apply_index(player, revision, index).unwrap();
        assert_eq!(game.snapshot(), sibling.snapshot());
        sibling.restore(&start).unwrap();
        assert_eq!(
            sibling.apply_index(player, revision, index),
            Err(Error::StaleRevision)
        );
        pay_child(&mut game);
        let study_stack_id = game.state.stack.last().unwrap().id;
        assert_eq!(
            game.state.stack.last().unwrap().cast.unwrap().origin,
            Zone::Hand
        );
        let remaining = game.observe(player).resolution_free_casts.unwrap();
        assert_eq!(
            (remaining.casts_remaining, remaining.remaining_mana_value),
            (Some(1), Some(3))
        );
        let expensive_half = child(&game, split, CastFace::SplitRight);
        reject(&mut game, expensive_half);
        assert!(
            game.legal_actions()
                .contains(&child(&game, split, CastFace::SplitLeft))
        );

        let mut only_one = game.clone();
        act(&mut only_one, Action::FinishResolutionCasts);
        settle(&mut only_one);
        assert_eq!(
            only_one.state.players[player.index()].cards_drawn_this_turn,
            2
        );
        assert_eq!(only_one.object_view(study).zone, Zone::Exile);
        assert_eq!(only_one.object_view(cancel).zone, Zone::Graveyard);

        let second = child(&game, cancel, CastFace::Normal);
        act(&mut game, second);
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Stack(study_stack_id),
            },
        );
        pay_child(&mut game);
        let committed = game.state.stack.last().unwrap().cast.unwrap();
        assert_eq!(committed.origin, Zone::Graveyard);
        assert_eq!(committed.method, CastMethod::Free);
        let third = child(&game, spare, CastFace::Normal);
        reject(&mut game, third);
        act(&mut game, Action::FinishResolutionCasts);
        assert_eq!(game.object_view(source).zone, Zone::Exile);
        settle(&mut game);
        assert_eq!(game.object_view(study).zone, Zone::Exile);
        assert_eq!(game.object_view(cancel).zone, Zone::Exile);
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
        assert_eq!(game.object_view(spare).zone, Zone::Hand);
    }
}

#[test]
fn discard_cost_creates_a_new_graveyard_object_for_the_second_spell() {
    let _fixture = fixture_rules::activate(&[(Card::Divination, &OFFER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Divination", Zone::Hand);
    let score = put(&mut game, player, "Big Score", Zone::Graveyard);
    offer(&mut game, source);
    let score_action = child(&game, score, CastFace::Normal);
    reject(&mut game, score_action.clone());
    let shock = put(&mut game, player, "Shock", Zone::Hand);
    let old = game.object_ref(shock);
    act(&mut game, score_action);
    act(&mut game, Action::ChooseAdditionalCost { object: old });
    pay_child(&mut game);
    assert_eq!(game.object_view(shock).zone, Zone::Graveyard);
    reject(
        &mut game,
        Action::CastExiledDuringResolution {
            object: old,
            face: CastFace::Normal,
        },
    );
    let current = child(&game, shock, CastFace::Normal);
    act(&mut game, current);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(player.other()),
        },
    );
    pay_child(&mut game);
    act(&mut game, Action::FinishResolutionCasts);
    settle(&mut game);
    assert_eq!(game.object_view(score).zone, Zone::Exile);
    assert_eq!(game.object_view(shock).zone, Zone::Exile);
    assert_eq!(game.state.players[player.other().index()].life, 18);
}
