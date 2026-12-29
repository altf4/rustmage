const TAP: ActivatedAbility = ActivatedAbility::TAP_COLORLESS;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        TAP,
        ActivatedAbility {
            cost: ActivationCost::mana(ManaCost::ZERO),
            program: &[Instruction::animate(
                Subject::Source,
                &AnimationSpec {
                    artifact: false,
                    creature_types: AnimationCreatureTypes::All,
                    base: Some((4, 3)),
                    keywords: Keywords::VIGILANCE,
                    duration: AnimationDuration::EndOfTurn,
                },
            )],
            ..TAP
        },
    ],
    extras: &CardExtras {
        snow: true,
        activation_snow_costs: &[(1, 3)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
