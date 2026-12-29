pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::grow(Subject::Targets, 2, 7),
            Instruction::Untap(Subject::Targets),
        ],
    ),
    ..CardRules::EMPTY
};
