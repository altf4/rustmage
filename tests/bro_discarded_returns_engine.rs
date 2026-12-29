//! A discard followed by a draw keeps the exact public arrivals across both instructions.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const WHEEL: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Discard {
                players: PlayerSet::Controller,
                amount: DiscardAmount::Hand,
                remember: Some(DiscardResult::Cards),
            },
            Instruction::Draw(PlayerSet::Controller, AmountValue::MovedCount),
            Instruction::ReturnDiscardedByManaValue {
                kinds: 1 | 16,
                minimum: 1,
                maximum: 3,
            },
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn discarded_artifacts_and_creatures_can_return_from_the_graveyard_or_replacement_exile() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &WHEEL)]);
    let player = Player::P1;
    for exile in [false, true] {
        let mut game = scenario(player);
        if exile {
            put(
                &mut game,
                player.other(),
                "Leyline of the Void",
                Zone::Battlefield,
            );
        }
        let zone = if exile { Zone::Exile } else { Zone::Graveyard };
        let existing = put(&mut game, player, "Grizzly Bears", zone);
        let artifact = put(&mut game, player, "Goblin Firebomb", Zone::Hand);
        let two = put(&mut game, player, "Grizzly Bears", Zone::Hand);
        let duplicate = put(&mut game, player, "Grizzly Bears", Zone::Hand);
        let three = put(&mut game, player, "Elvish Archdruid", Zone::Hand);
        let instant = put(&mut game, player, "Shock", Zone::Hand);
        let land = spawn(&mut game, player, Card::Plains, Zone::Hand);
        let spell = spawn(&mut game, player, Card::Divination, Zone::Hand);
        cast(&mut game, spell, None);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        for card in [land, three, instant, duplicate, artifact, two] {
            assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
            assert_eq!(game.object_view(land).zone, Zone::Hand);
            act(&mut game, Action::Discard { card });
        }
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 6);
        for id in [artifact, two, duplicate, three, instant, land] {
            assert_eq!(game.object_view(id).zone, zone);
        }
        let select = |game: &Game, id| Action::ChooseEffectObject {
            object: game.object_ref(id),
        };
        for id in [existing, instant, land] {
            let invalid = select(&game, id);
            reject(&mut game, invalid);
        }
        let mut decline = game.clone();
        act(&mut decline, Action::FinishEffectChoice);
        settle(&mut decline);
        assert_eq!(decline.object_view(artifact).zone, zone);
        for id in [artifact, two] {
            let action = select(&game, id);
            act(&mut game, action);
        }
        let invalid = select(&game, duplicate);
        reject(&mut game, invalid);
        assert_eq!(game.object_view(artifact).zone, zone);
        let action = select(&game, three);
        act(&mut game, action);
        act(&mut game, Action::FinishEffectChoice);
        settle(&mut game);
        for id in [artifact, two, three] {
            assert_eq!(game.object_view(id).zone, Zone::Battlefield);
        }
        assert_eq!(game.object_view(duplicate).zone, zone);
        assert_eq!(game.object_view(existing).zone, zone);
    }
}
