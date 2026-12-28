pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::Upkeep,
                relation: CastRelation::You,
                guard: StepGuard::Always,
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::RemoveSourceCounterIfAny {
                    kind: CounterKind::Oil,
                    skip: 0,
                },
                Instruction::IfAmountAtLeast {
                    value: AmountValue::SourceCounterQuantity(CounterKind::Oil),
                    minimum: 1,
                    skip: 1,
                },
                Instruction::Skip(1),
                Instruction::LoseGame(PlayerSet::Controller),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::CreatureDies {
                relation: CastRelation::Opponent,
                other: false,
                nontoken: false,
                subtype: None,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::LoseLife(
                PlayerSet::Opponent,
                AmountValue::Fixed(2),
            )],
        },
    ],
    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::Oil, 4)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
