pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::IfTargetManaValueAtMost {
                maximum: 3,
                skip: 3,
            },
            Instruction::Exile,
            Instruction::surveil(2),
            Instruction::Skip(1),
            Instruction::Exile,
        ],
    ),
    ..CardRules::EMPTY
};
