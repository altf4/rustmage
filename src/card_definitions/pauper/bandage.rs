pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[
            Instruction::PreventNextDamageToTarget {
                amount: AmountValue::Fixed(1),
            },
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
