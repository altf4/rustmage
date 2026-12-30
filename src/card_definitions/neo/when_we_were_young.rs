pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(2, TargetRule::CREATURE),
        &[
            Instruction::grow(Subject::Targets, 2, 2),
            Instruction::IfResolvedStatAtLeast {
                value: ResolvedStatValue::Stat(StatValue::Count(CountFilter::controlled(
                    ARTIFACT_KIND,
                ))),
                minimum: 1,
                skip: 2,
            },
            Instruction::IfResolvedStatAtLeast {
                value: ResolvedStatValue::Stat(StatValue::Count(CountFilter::controlled(
                    ENCHANTMENT_KIND,
                ))),
                minimum: 1,
                skip: 1,
            },
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::LIFELINK,
            },
        ],
    ),
    ..CardRules::EMPTY
};
