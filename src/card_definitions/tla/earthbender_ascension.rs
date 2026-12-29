// Direct typed behavior from Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::your_permanent(2)),
            program: &[
                Instruction::AnimateEarthbendTargets,
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 2),
                Instruction::RegisterEarthbendReturn,
                Instruction::search(SearchSpec::to_battlefield(SearchFilter::BasicLand, 1, true)),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::LandEntersYou,
            targets: TargetPlan::NONE,
            program: &[Instruction::PutSourceCounterReflexive {
                kind: CounterKind::Quest,
                amount: 1,
                ability: 2,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::InterveningIf {
                event: &TriggerCondition::Reflexive,
                guard: StepGuard::Expression {
                    value: StatValue::SourceCounters(CounterKind::Quest),
                    minimum: Some(4),
                    maximum: None,
                },
            },
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::TRAMPLE,
                },
            ],
        },
    ],
    ..CardRules::EMPTY
};
