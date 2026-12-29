pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::grow(Subject::Targets, 3, 0),
            Instruction::ManifestDreadWhenTargetDies,
        ],
    ),
    ..CardRules::EMPTY
};
