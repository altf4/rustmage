pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::grow(Subject::Targets, -3, -3),
            Instruction::lose_life(3),
        ],
    ),
    ..CardRules::EMPTY
};
