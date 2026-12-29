// Direct typed behavior from Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::your_permanent(LAND_KIND)),
            program: &[
                Instruction::AnimateEarthbendTargets,
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 2),
                Instruction::RegisterEarthbendReturn,
                Instruction::search(SearchSpec::to_battlefield(SearchFilter::BasicLand, 1, true)),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::LANDFALL,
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
                guard: StepGuard::at_least(StatValue::SourceCounters(CounterKind::Quest), 4),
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
