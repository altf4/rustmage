use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const PROVIDER: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::InstantSorceryOrdinal(1),
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ExileRandomGraveyardCardLinked(SearchFilter::Kinds(4 | 8)),
            Instruction::CopyLinkedExileCardsCastFree,
        ],
    }],
    ..CardRules::EMPTY
};

fn trigger_with_shock(game: &mut Game, player: Player) -> CardId {
    let shock = put(game, player, "Shock", Zone::Hand);
    cast(game, shock, Some(Target::Player(player.other())));
    act(game, Action::Pass);
    act(game, Action::Pass);
    shock
}

fn finish(game: &mut Game) {
    act(game, Action::FinishResolutionCasts);
    settle(game);
}

#[test]
fn a_missed_exile_still_offers_copies_of_the_exact_previously_linked_cards() {
    let provider = Card::from_name("Candy Trail").unwrap();
    let _rules = fixture_rules::activate(&[(provider, &PROVIDER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Candy Trail", Zone::Battlefield);
    let card = put(&mut game, player, "Opt", Zone::Graveyard);
    let ineligible = put(&mut game, player, "Forest", Zone::Graveyard);

    let original = trigger_with_shock(&mut game, player);
    assert_eq!(game.object_view(card).zone, Zone::Exile);
    assert_eq!(game.object_view(ineligible).zone, Zone::Graveyard);
    assert!(matches!(
        game.state.pending,
        Pending::ResolutionCasts { .. }
    ));
    finish(&mut game);

    game.move_object(original, Zone::Exile);
    game.state.turn += 1;
    game.state.players[player.index()].instant_sorcery_cast_this_turn = 0;
    let original = trigger_with_shock(&mut game, player);
    let copies = game
        .state
        .resolution_free_casts
        .as_ref()
        .unwrap()
        .remaining
        .clone();
    assert_eq!(copies.len(), 1);
    let copy = copies[0];
    assert_ne!(copy.card, card);
    assert_eq!(
        game.object_view(copy.card).card,
        game.object_view(card).card
    );

    finish(&mut game);
    assert_eq!(game.object_view(original).zone, Zone::Graveyard);
    assert_eq!(game.object_view(card).zone, Zone::Exile);
    assert_ne!(game.object_ref(copy.card), copy);

    game.move_object(original, Zone::Exile);
    game.move_object(source, Zone::Exile);
    game.move_object(source, Zone::Battlefield);
    game.state.turn += 1;
    game.state.players[player.index()].instant_sorcery_cast_this_turn = 0;
    trigger_with_shock(&mut game, player);
    assert!(game.state.resolution_free_casts.is_none());
    settle(&mut game);
}

#[test]
fn the_pending_trigger_casts_both_card_copies_in_reverse_exile_order_after_departure() {
    let provider = Card::from_name("Candy Trail").unwrap();
    let _rules = fixture_rules::activate(&[(provider, &PROVIDER)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Candy Trail", Zone::Battlefield);
    let draw = put(&mut game, player, "Divination", Zone::Graveyard);
    let first = trigger_with_shock(&mut game, player);
    finish(&mut game);
    game.move_object(first, Zone::Exile);

    game.state.turn += 1;
    game.state.players[player.index()].instant_sorcery_cast_this_turn = 0;
    let damage = put(&mut game, player, "Shock", Zone::Graveyard);
    let original = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, original, Some(Target::Player(player.other())));
    game.move_object(source, Zone::Graveyard);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.object_view(damage).zone, Zone::Exile);
    let candidates = &game.state.resolution_free_casts.as_ref().unwrap().remaining;
    let [draw_copy, damage_copy] = candidates.as_slice() else {
        panic!("expected one copy of each card linked to the departed source");
    };
    let (draw_copy, damage_copy) = (*draw_copy, *damage_copy);
    assert_eq!(
        game.object_view(draw_copy.card).card,
        game.object_view(draw).card
    );
    assert_eq!(
        game.object_view(damage_copy.card).card,
        game.object_view(damage).card
    );

    let cast_damage = Action::CastExiledDuringResolution {
        object: damage_copy,
        face: CastFace::Normal,
    };
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == cast_damage)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, cast_damage);
    assert_eq!(game.snapshot(), indexed.snapshot());
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(player.other()),
        },
    );
    if game.state.announcing.is_some() {
        pay(&mut game);
    }
    act(
        &mut game,
        Action::CastExiledDuringResolution {
            object: draw_copy,
            face: CastFace::Normal,
        },
    );
    if game.state.announcing.is_some() {
        pay(&mut game);
    }
    if matches!(game.state.pending, Pending::ResolutionCasts { .. }) {
        act(&mut game, Action::FinishResolutionCasts);
    }
    assert_eq!(game.state.stack.len(), 3);
    assert_eq!(
        game.state.players[player.index()].instant_sorcery_cast_this_turn,
        3
    );
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 2);
    for object in [draw, damage] {
        assert_eq!(game.object_view(object).zone, Zone::Exile);
    }
}
