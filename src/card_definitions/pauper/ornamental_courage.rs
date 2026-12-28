pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::Untap,
            Instruction::grow(Subject::Targets, 1, 3),
        ],
    ),
    ..CardRules::EMPTY
};
