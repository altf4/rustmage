// Direct typed behavior from Oracle and pinned XMage sources; admission awaits tests.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::up_to(1, TargetRule::CREATURE),
            program: &[Instruction::AirbendTargets],
        },
        TriggeredAbility {
            condition: TriggerCondition::YOUR_CREATURE_ENTERS,
            targets: TargetPlan::NONE,
            program: &[Instruction::put_counters(
                Subject::Source,
                CounterKind::Quest,
                1,
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::InterveningIf {
                event: &TriggerCondition::YOUR_END_STEP,
                guard: StepGuard::Expression {
                    value: StatValue::SourceCounters(CounterKind::Quest),
                    minimum: Some(4),
                    maximum: None,
                },
            },
            targets: TargetPlan::up_to(1, TargetRule::YOUR_CREATURE),
            program: &[Instruction::BlinkImmediately {
                counter: None,
                tapped: false,
            }],
        },
    ],
    ..CardRules::EMPTY
};
