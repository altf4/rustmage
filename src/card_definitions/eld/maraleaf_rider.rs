pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter::FOOD)),
            ..ActivationCost::ZERO
        },
        one(TargetRule::CREATURE),
        &[Instruction::RequireTargetBlockSource],
    )],
    ..CardRules::EMPTY
};
