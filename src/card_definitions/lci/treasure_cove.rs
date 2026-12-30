pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                    subtype: Some("Treasure"),
                    ..SacrificeFilter::ANY
                })),
                ..ActivationCost::TAP
            },
            &[Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};
