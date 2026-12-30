pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::Attacking,
        }),
        &[
            Instruction::grow(Subject::Targets, 3, 3),
            Instruction::IfTargetKinds {
                group: 0,
                kinds: ARTIFACT_KIND,
                skip: 1,
            },
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::TRAMPLE,
            },
        ],
    ),
    ..CardRules::EMPTY
};
