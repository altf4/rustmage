pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::Untap(Subject::Targets),
            Instruction::grow(Subject::Targets, 3, 3),
        ],
    ),
    ..CardRules::EMPTY
};
