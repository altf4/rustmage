pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::IfTargetManaValueAtMost {
                maximum: 3,
                skip: 3,
            },
            Instruction::ReturnToHand,
            Instruction::Scry(1),
            Instruction::Skip(1),
            Instruction::ReturnToHand,
        ],
    ),
    ..CardRules::EMPTY
};
