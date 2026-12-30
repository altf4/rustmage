pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::Untap(Subject::Targets),
            Instruction::grow(Subject::Targets, 2, 2),
            Instruction::AllowAdditionalBlocks {
                subject: Subject::Targets,
                additional: Some(1),
            },
        ],
    ),
    ..CardRules::EMPTY
};
