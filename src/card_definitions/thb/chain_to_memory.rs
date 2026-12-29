pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::grow(Subject::Targets, -4, 0),
            Instruction::scry(2),
        ],
    ),
    ..CardRules::EMPTY
};
