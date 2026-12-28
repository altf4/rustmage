// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    extras: &CardExtras {
        spectacle_cost: Some(ManaCost {
            colored: [0, 0, 2, 0, 0, 0],
            generic: 1,
        }),
        ..CardExtras::EMPTY
    },
    keywords: Keywords::FLYING.union(Keywords::TRAMPLE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::damage_players(PlayerSet::Each, 1),
            Instruction::If {
                guard: StepGuard::Threshold {
                    value: StepValue::Life,
                    minimum: None,
                    maximum: Some(10),
                },
                skip: 1,
            },
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
        ],
    }],
    ..CardRules::EMPTY
};
