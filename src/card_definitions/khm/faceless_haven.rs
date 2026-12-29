pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::ZERO),
            &[Instruction::animate(
                Subject::Source,
                &AnimationSpec {
                    creature_types: AnimationCreatureTypes::All,
                    base: Some((4, 3)),
                    keywords: Keywords::VIGILANCE,
                    ..AnimationSpec::UNTIL_END_OF_TURN
                },
            )],
        ),
    ],
    extras: &CardExtras {
        snow: true,
        activation_snow_costs: &[(1, 3)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
