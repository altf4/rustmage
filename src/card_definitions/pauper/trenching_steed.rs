pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter::LAND)),
            ..ActivationCost::ZERO
        },
        &[Instruction::grow(Subject::Source, 0, 3)],
    )],
    ..CardRules::EMPTY
};
