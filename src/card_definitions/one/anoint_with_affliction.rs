pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::IfTargetManaValueAtMost {
                maximum: 3,
                skip: 1,
            },
            Instruction::Skip(1),
            Instruction::IfTargetControllerPoisonAtLeast {
                minimum: 3,
                skip: 1,
            },
            Instruction::Exile,
        ],
    ),
    ..CardRules::EMPTY
};
