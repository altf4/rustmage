use crate::support::*;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const SPIRIT: Card = Card::from_catalogue_id(5618);
const CUSTODY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ExileTopFaceDownCreateToken {
            token: SPIRIT,
            departure: 0,
        }],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::DelayedTargetEvent,
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnEventCardToHand],
    }],
    ..CardRules::EMPTY
};

fn make_tokens(game: &mut Game, player: Player) -> Vec<CardId> {
    let first = game.state.objects.len() as CardId;
    let spell = spawn(game, player, Card::Divination, Zone::Hand);
    cast(game, spell, None);
    settle(game);
    assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
    game.observe(player)
        .objects
        .into_iter()
        .filter(|object| {
            object.id >= first && object.card == SPIRIT && object.zone == Zone::Battlefield
        })
        .map(|object| object.id)
        .collect()
}

#[test]
fn each_actual_token_cohort_returns_its_own_hidden_card_on_its_first_departure() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &CUSTODY)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        put(&mut game, player, "Doubling Season", Zone::Battlefield);
        let second = put(&mut game, player, "Bear Cub", Zone::Library);
        let first = put(&mut game, player, "Hill Giant", Zone::Library);
        let first_tokens = make_tokens(&mut game, player);
        let second_tokens = make_tokens(&mut game, player);
        assert_eq!((first_tokens.len(), second_tokens.len()), (2, 2));
        game.record_control(game.object_ref(first_tokens[1]), player.other(), None);
        game.refresh_controllers();
        assert_eq!(game.object_view(first_tokens[1]).controller, player.other());
        for viewer in [player, player.other()] {
            let observation = game.observe(viewer);
            assert_eq!(
                observation.objects.iter().any(|object| object.id == first),
                viewer == player
            );
            assert_eq!(
                observation.objects.iter().any(|object| object.id == second),
                viewer == player
            );
            let watches = observation.delayed_target_events.unwrap();
            assert_eq!(watches.len(), 2);
            assert!(watches.iter().all(|row| row.packet.return_link.is_none()));
        }

        for (token, returned, held) in [
            (first_tokens[1], first, second),
            (second_tokens[0], second, first),
        ] {
            let removal = put(&mut game, player, "Murder", Zone::Hand);
            cast(&mut game, removal, Some(Target::Card(token)));
            act(&mut game, Action::Pass);
            act(&mut game, Action::Pass);
            let view = game.observe(player.other());
            assert_eq!(view.stack.len(), 1);
            assert!(view.stack[0].return_link.is_none());
            assert!(!view.objects.iter().any(|object| object.id == returned));
            let before = game.snapshot();
            let actor = game.actor().unwrap();
            let index = game
                .legal_actions()
                .iter()
                .position(|action| *action == Action::Pass)
                .unwrap();
            let mut fork = game.clone();
            fork.apply_index(actor, fork.revision(), index).unwrap();
            act(&mut game, Action::Pass);
            assert_eq!(fork.snapshot(), game.snapshot());
            settle(&mut game);
            assert_eq!(game.object_view(returned).zone, Zone::Hand);
            assert_eq!(
                game.object_view(held).zone,
                if held == second {
                    Zone::Exile
                } else {
                    Zone::Hand
                }
            );
            fork.restore(&before).unwrap();
            assert_eq!(fork.snapshot(), before);
        }
        let removal = put(&mut game, player, "Murder", Zone::Hand);
        cast(&mut game, removal, Some(Target::Card(first_tokens[0])));
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert!(game.observe(player).stack.is_empty());
    }
}

#[test]
fn an_empty_library_still_creates_the_watched_token() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &CUSTODY)]);
    let player = Player::P0;
    let mut game = scenario(player);
    while let Some(card) = game.top_library_card(player) {
        game.move_object(card, Zone::Graveyard);
    }
    let before = game.hand_count(player);
    let tokens = make_tokens(&mut game, player);
    assert_eq!(tokens.len(), 1);
    let removal = put(&mut game, player, "Murder", Zone::Hand);
    cast(&mut game, removal, Some(Target::Card(tokens[0])));
    settle(&mut game);
    assert_eq!(game.hand_count(player), before);
}
