pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::DamageCreaturesWithKeyword {
            keyword: Keywords::FLYING,
            amount: AmountValue::Fixed(2),
        }],
    ),
    ..CardRules::EMPTY
};
