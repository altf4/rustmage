pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::grow(Subject::Targets, -3, 0),
            Instruction::scry(1),
        ],
    ),
    ..CardRules::EMPTY
};
