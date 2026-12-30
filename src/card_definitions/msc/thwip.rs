pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::grow(Subject::Targets, 2, 2),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::FLYING,
            },
            Instruction::IfSubject {
                subject: Subject::Targets,
                filter: CreatureFilter::ANY.with_subtype("Spider"),
                skip: 1,
            },
            Instruction::gain_life(2),
        ],
    ),
    ..CardRules::EMPTY
};
