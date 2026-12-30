pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::VIGILANCE,
            },
            Instruction::cannot_be_blocked(Subject::Targets),
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
