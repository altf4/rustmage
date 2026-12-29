pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter::LAND)),
            ..ActivationCost::ZERO
        },
        one(TargetRule::Any),
        &[Instruction::PreventNextDamageToTarget {
            amount: AmountValue::Fixed(2),
        }],
    )],
    ..CardRules::EMPTY
};
