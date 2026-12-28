//! A targeted player owns the optional bounded discard and draws their actual count.
use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const DISCARD_DRAW: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Player {
            opponent_only: false,
        })),
        &[Instruction::DiscardThenDraw {
            players: PlayerSet::Targeted,
            count: DiscardCount::UpTo(AmountValue::ChosenX),
            bonus: 0,
        }],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn target_chooses_any_number_up_to_x_and_receives_each_draw() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &DISCARD_DRAW)]);
    for player in [Player::P0, Player::P1] {
        for target in [player, player.other()] {
            for (x, count) in [(0, 0), (2, 0), (2, 1), (2, 2), (4, 3)] {
                let mut game = scenario(player);
                let spell = put(&mut game, player, "Divination", Zone::Hand);
                let hand = ["Mountain", "Swamp", "Plains"]
                    .map(|name| put(&mut game, target, name, Zone::Hand));
                act(&mut game, Action::AnnounceCast { card: spell });
                act(&mut game, Action::ChooseX { value: x });
                act(
                    &mut game,
                    Action::ChooseTarget {
                        target: Target::Player(target),
                    },
                );
                if game.legal_actions().contains(&Action::FinishTargets) {
                    act(&mut game, Action::FinishTargets);
                }
                pay(&mut game);
                act(&mut game, Action::Pass);
                act(&mut game, Action::Pass);
                for &card in hand.iter().take(count) {
                    assert_eq!(game.actor(), Some(target));
                    assert!(
                        !game
                            .observe(target.other())
                            .objects
                            .iter()
                            .any(|o| o.id == card)
                    );
                    act(&mut game, Action::Discard { card });
                }
                if game.legal_actions().contains(&Action::DeclineEffectPayment) {
                    act(&mut game, Action::DeclineEffectPayment);
                }
                settle(&mut game);
                assert_eq!(
                    game.state.players[target.index()].cards_drawn_this_turn,
                    count as u64
                );
                assert_eq!(
                    game.state.players[target.other().index()].cards_drawn_this_turn,
                    0
                );
                assert_eq!(
                    hand.iter()
                        .filter(|id| game.object_view(**id).zone == Zone::Graveyard)
                        .count(),
                    count
                );
            }
        }
    }
}
