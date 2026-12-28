pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::AllowAdditionalBlocks {
            subject: Subject::Targets,
            additional: None,
        }],
    ),
    ..CardRules::EMPTY
};
