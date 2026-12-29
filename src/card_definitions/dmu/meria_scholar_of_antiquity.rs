const ABILITY: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);

const fn artifact_taps(amount: u32) -> AdditionalCost {
    AdditionalCost {
        kind: EffectChoiceKind::TapPermanents(amount),
        filter: SacrificeFilter {
            tokens: Some(false),
            ..SacrificeFilter::ARTIFACT
        },
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                additional: Some(artifact_taps(1)),
                ..ActivationCost::ZERO
            },
            program: &[Instruction::AddMana(ManaProduction::colored(
                ChoiceColor::Green,
                1,
            ))],
            ..ABILITY
        },
        ActivatedAbility {
            cost: ActivationCost {
                additional: Some(artifact_taps(2)),
                ..ActivationCost::ZERO
            },
            program: &[Instruction::ExileTopPlay {
                player: PlayerSet::Controller,
                amount: AmountValue::Fixed(1),
                next_turn: false,
            }],
            ..ABILITY
        },
    ],
    ..CardRules::EMPTY
};
