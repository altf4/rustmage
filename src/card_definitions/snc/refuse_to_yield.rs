pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::grow(Subject::Targets, 2, 7),
            Instruction::Untap,
        ],
    ),
    ..CardRules::EMPTY
};
