//! Values sampled from the spell or ability payment, before the payer gets priority again.
use crate::{eld::branch, support::*};
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const P: Player = Player::P0;

#[test]
fn threshold_remembers_live_toughness_at_payment_even_after_the_object_returns() {
    const RULES: CardRules = CardRules {
        effect: Effect::Permanent,
        activated: &[ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                tap: true,
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::Sacrifice,
                    filter: SacrificeFilter {
                        kinds: 1,
                        other: false,
                        keywords: Keywords::NONE,
                        source_only: false,
                        nonland: false,
                        tokens: None,
                        subtype: None,
                        artifact_enchantment_or_token: false,
                    },
                }),
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::IfAmountAtLeast {
                    value: AmountValue::SacrificedToughness,
                    minimum: 4,
                    skip: 1,
                },
                Instruction::Draw(PlayerSet::Controller, 1),
            ],
            cycling: false,
            exhaust: false,
            once_per_turn: false,
            sorcery: false,
        }],
        ..CardRules::EMPTY
    };
    let card = Card::from_name("Soul-Guide Lantern").unwrap();
    let _scope = fixture_rules::activate(&[(card, &RULES)]);
    for (bonus, draws) in [(1, 0), (2, 1)] {
        let mut game = scenario(P);
        let source = spawn(&mut game, P, card, Zone::Battlefield);
        let paid = spawn(&mut game, P, Card::GrizzlyBears, Zone::Battlefield);
        game.add_counter(paid, CounterKind::PlusOne, bonus);
        branch(
            &mut game,
            Action::AnnounceActivate {
                card: source,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        let object = game.object_ref(paid);
        branch(&mut game, Action::ChooseAdditionalCost { object });
        if matches!(game.state.pending, Pending::PayCosts { .. }) {
            pay(&mut game);
        }
        assert!(game.object_view(source).tapped);
        assert_eq!(game.object_view(paid).zone, Zone::Graveyard);
        game.move_object(paid, Zone::Battlefield);
        assert_eq!(stats(&game, paid), (2, 2));
        settle(&mut game);
        assert_eq!(game.state.players[0].cards_drawn_this_turn, draws);
    }
}
