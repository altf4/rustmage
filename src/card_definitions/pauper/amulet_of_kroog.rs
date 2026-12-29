pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(generic(2))
        },
        one(TargetRule::Any),
        &[Instruction::PreventNextDamageToTarget {
            amount: AmountValue::Fixed(1),
        }],
    )],
    ..CardRules::EMPTY
};
