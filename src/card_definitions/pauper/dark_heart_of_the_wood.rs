pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                subtype: Some("Forest"),
                ..SacrificeFilter::ANY
            })),
            ..ActivationCost::ZERO
        },
        &[Instruction::gain_life(3)],
    )],
    ..CardRules::EMPTY
};
