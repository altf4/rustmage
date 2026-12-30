pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter::LAND)),
            ..ActivationCost::ZERO
        },
        one(TargetRule::ENCHANTMENT),
        &[Instruction::DESTROY],
    )],
    ..CardRules::EMPTY
};
