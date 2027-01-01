pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[
            Instruction::scry(3),
            Instruction::RevealTopRememberManaValue,
            Instruction::damage_amount(AmountValue::MovedCount),
        ],
    ),
    ..CardRules::EMPTY
};
