//! Successive token instructions sample X independently of either replacement-adjusted result.
use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const TEMPORARY: Keywords = Keywords::HASTE.union(Keywords::MENACE);
const UPRISING: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::CreateTokensWithTemporaryKeywords {
                token: Card::DrakeToken,
                amount: AmountValue::ChosenX,
                keywords: TEMPORARY,
            },
            Instruction::CreateTokens {
                players: PlayerSet::Opponent,
                token: Card::DrakeToken,
                amount: AmountValue::Reduced {
                    value: &AmountValue::ChosenX,
                    by: 1,
                },
                tapped: false,
            },
        ],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn x_and_x_minus_one_create_independent_replacement_aware_batches() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &UPRISING)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let old =
            game.create_token_batch_capture(player, Card::DrakeToken, 1, false, None, true)[0];
        put(&mut game, player, "Doubling Season", Zone::Battlefield);
        put(
            &mut game,
            player.other(),
            "Doubling Season",
            Zone::Battlefield,
        );
        let card = put(&mut game, player, "Shock", Zone::Hand);
        game.state.players[player.index()].mana = [0, 0, 0, 1, 0, 3];
        act(&mut game, Action::AnnounceCast { card });
        let checkpoint = game.snapshot();
        for value in [0, 1, 3] {
            game.restore(&checkpoint).unwrap();
            let action = Action::ChooseX { value };
            let index = game
                .legal_actions()
                .iter()
                .position(|legal| *legal == action)
                .unwrap();
            let mut indexed = game.clone();
            indexed
                .apply_index(player, indexed.revision(), index)
                .unwrap();
            act(&mut game, action);
            assert_eq!(game.snapshot(), indexed.snapshot());
            pay(&mut game);
            settle(&mut game);
            let mut counts = [0, 0];
            for (i, object) in game.state.objects.iter().enumerate() {
                let id = i as CardId;
                if object.zone == Zone::Battlefield
                    && object.card == Card::DrakeToken
                    && id != old.card
                {
                    let own = object.controller == player;
                    counts[usize::from(!own)] += 1;
                    for keyword in [Keywords::HASTE, Keywords::MENACE] {
                        assert_eq!(game.keywords(id).contains(keyword), own);
                    }
                }
            }
            assert_eq!(counts, [2 * value, 2 * value.saturating_sub(1)]);
            assert!(!game.keywords(old.card).contains(Keywords::HASTE));
            game.finish_cleanup();
            for (i, object) in game.state.objects.iter().enumerate() {
                if object.zone == Zone::Battlefield && object.card == Card::DrakeToken {
                    for keyword in [Keywords::HASTE, Keywords::MENACE] {
                        assert!(!game.keywords(i as CardId).contains(keyword));
                    }
                }
            }
        }
    }
}
