pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[Instruction::PreventNextDamageToTarget {
            amount: AmountValue::Fixed(4),
        }],
    ),
    ..CardRules::EMPTY
};
