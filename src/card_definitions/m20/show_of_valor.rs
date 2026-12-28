pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::grow(Subject::Targets, 2, 4)],
    ),
    ..CardRules::EMPTY
};
