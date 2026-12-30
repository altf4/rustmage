// Typed rules from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::grow(Subject::Targets, 2, 6),
            Instruction::AllowAdditionalBlocks {
                subject: Subject::Targets,
                additional: None,
            },
        ],
    ),
    ..CardRules::EMPTY
};
