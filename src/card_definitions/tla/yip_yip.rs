pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::YOUR_CREATURE),
        &[
            Instruction::grow(Subject::Targets, 2, 2),
            Instruction::IfSubject {
                subject: Subject::Targets,
                filter: CreatureFilter::ANY.with_subtype("Ally"),
                skip: 1,
            },
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::FLYING,
            },
        ],
    ),
    ..CardRules::EMPTY
};
