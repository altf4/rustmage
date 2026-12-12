//! Invoke the Ancients gives a separate non-targeted choice to every actual token.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const KINDS: &[CounterKind] = &[
    CounterKind::Vigilance,
    CounterKind::Reach,
    CounterKind::Trample,
];
const CREATE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::CreateTokensScaledRememberEntrants {
                token: Card::DrakeToken,
                amount: AmountValue::Fixed(2),
                tapped: false,
            },
            Instruction::ChooseCounterKindForEachRememberedEntrant(KINDS),
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn doubled_tokens_each_choose_a_counter_then_apply_all_placements() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &CREATE)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let old =
            game.create_token_batch_capture(player, Card::DrakeToken, 1, false, None, true)[0];
        put(&mut game, player, "Doubling Season", Zone::Battlefield);
        let source = put(&mut game, player, "Shock", Zone::Hand);
        cast(&mut game, source, None);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        let checkpoint = game.snapshot();
        let mut recipients = Vec::new();
        for kind in [KINDS[0], KINDS[1], KINDS[1], KINDS[2]] {
            let actions = game.legal_actions();
            let counters: Vec<_> = actions
                .iter()
                .filter_map(|action| match *action {
                    Action::ChooseEntrantCounterKind { object, counter } => Some((object, counter)),
                    _ => None,
                })
                .collect();
            let object = counters.first().expect("counter decision").0;
            assert_eq!(
                counters,
                KINDS.iter().map(|&kind| (object, kind)).collect::<Vec<_>>()
            );
            assert_ne!(old, object);
            assert!(!recipients.iter().any(|&(previous, _)| previous == object));
            recipients.push((object, kind));
            for &(recipient, _) in &recipients {
                assert!(
                    KINDS
                        .iter()
                        .all(|&kind| game.counter_count(recipient.card, kind) == 0)
                );
            }
            reject(
                &mut game,
                Action::ChooseEntrantCounterKind {
                    object: old,
                    counter: kind,
                },
            );
            reject(
                &mut game,
                Action::ChooseEntrantCounterKind {
                    object,
                    counter: CounterKind::Flying,
                },
            );
            let choice = Action::ChooseEntrantCounterKind {
                object,
                counter: kind,
            };
            let index = actions.iter().position(|action| action == &choice).unwrap();
            let mut indexed = game.clone();
            indexed
                .apply_index(player, indexed.revision(), index)
                .unwrap();
            act(&mut game, choice);
            assert_eq!(indexed.snapshot(), game.snapshot());
        }
        settle(&mut game);
        for (object, kind) in recipients {
            for &counter in KINDS {
                assert_eq!(
                    game.counter_count(object.card, counter),
                    if kind == counter { 2 } else { 0 }
                );
            }
        }
        assert!(
            KINDS
                .iter()
                .all(|&kind| game.counter_count(old.card, kind) == 0)
        );
        game.restore(&checkpoint).unwrap();
        assert!(
            game.legal_actions()
                .iter()
                .any(|action| matches!(action, Action::ChooseEntrantCounterKind { .. }))
        );
    }
}
