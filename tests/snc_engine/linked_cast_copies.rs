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
