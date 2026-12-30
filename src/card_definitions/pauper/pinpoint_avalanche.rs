pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::Damage {
            amount: AmountValue::Fixed(4),
            mode: DamageMode::Unpreventable,
        }],
    ),
    ..CardRules::EMPTY
};
