pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::IfTargetManaValueAtMost {
                maximum: AmountValue::Fixed(3),
                skip: 1,
            },
            Instruction::Skip(1),
            Instruction::IfTargetControllerPoisonAtLeast {
                minimum: 3,
                skip: 1,
            },
            Instruction::EXILE,
        ],
    ),
    ..CardRules::EMPTY
};
