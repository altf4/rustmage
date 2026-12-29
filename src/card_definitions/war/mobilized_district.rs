pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        activation_generic_reductions: &[(
            1,
            ActivationGenericReduction::Stat {
                value: StatValue::LegendaryCreaturesOrPlaneswalkersYouControl,
                multiplier: 1,
            },
        )],
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost::mana(generic(4)),
            &[Instruction::animate(
                Subject::Source,
                &AnimationSpec {
                    creature_types: AnimationCreatureTypes::Named(&["Citizen"]),
                    base: Some((3, 3)),
                    keywords: Keywords::VIGILANCE,
                    ..AnimationSpec::UNTIL_END_OF_TURN
                },
            )],
        ),
    ],
    ..CardRules::EMPTY
};
