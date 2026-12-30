pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::IfTargetHasToxic { skip: 2 },
            Instruction::damage(4),
            Instruction::Skip(1),
            Instruction::damage(2),
        ],
    ),
    ..CardRules::EMPTY
};
