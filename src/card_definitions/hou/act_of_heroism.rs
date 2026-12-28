pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::Untap,
            Instruction::Grow {
                subject: Subject::Targets,
                power: 2,
                toughness: 2,
            },
            Instruction::AllowAdditionalBlocks {
                subject: Subject::Targets,
                additional: Some(1),
            },
        ],
    ),
    ..CardRules::EMPTY
};
