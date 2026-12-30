pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::Any),
        &[Instruction::PreventNextDamageToTarget {
            amount: AmountValue::Fixed(2),
        }],
    )],
    ..CardRules::EMPTY
};
