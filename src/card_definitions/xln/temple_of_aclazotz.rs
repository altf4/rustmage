pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_BLACK,
        ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter::CREATURE)),
                ..ActivationCost::TAP
            },
            &[Instruction::GainLife(
                PlayerSet::Controller,
                AmountValue::SacrificedToughness,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
