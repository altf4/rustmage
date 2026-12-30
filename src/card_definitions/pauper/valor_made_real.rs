pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::AllowAdditionalBlocks {
            subject: Subject::Targets,
            additional: None,
        }],
    ),
    ..CardRules::EMPTY
};
