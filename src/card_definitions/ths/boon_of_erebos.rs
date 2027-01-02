pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::grow(Subject::Targets, 2, 0),
            Instruction::Regenerate(Subject::Targets),
            Instruction::lose_life(2),
        ],
    ),
    ..CardRules::EMPTY
};
