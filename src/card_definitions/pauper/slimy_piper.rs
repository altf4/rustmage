pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::If {
                guard: StepGuard::at_least(
                    StatValue::Count(CountFilter::controlled(CREATURE_KIND)),
                    4,
                ),
                skip: 3,
            },
            Instruction::grow(Subject::Source, 2, 2),
            Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::INDESTRUCTIBLE,
            },
            Instruction::Skip(1),
            Instruction::grow(Subject::Source, 1, 1),
        ],
    }],
    ..CardRules::EMPTY
};
