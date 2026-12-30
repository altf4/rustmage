pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[
            Instruction::If {
                guard: StepGuard::at_least(
                    StatValue::NamedCount {
                        filter: CountFilter::controlled(CREATURE_KIND),
                        name: "Bogbrew Witch",
                    },
                    1,
                ),
                skip: 2,
            },
            Instruction::grow(Subject::Targets, -4, -4),
            Instruction::Skip(1),
            Instruction::grow(Subject::Targets, -1, -1),
        ],
    }],
    ..CardRules::EMPTY
};
