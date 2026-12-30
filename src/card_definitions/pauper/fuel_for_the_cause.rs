pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SPELL),
        &[
            Instruction::Counter,
            Instruction::Proliferate(AmountValue::Fixed(1)),
        ],
    ),
    ..CardRules::EMPTY
};
