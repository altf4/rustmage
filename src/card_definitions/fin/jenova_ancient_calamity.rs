pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 5),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::BeginCombat,
                relation: CastRelation::You,
                guard: StepGuard::Always,
            },
            targets: TargetPlan::up_to(1, TargetRule::OTHER_CREATURE),
            program: &[
                Instruction::PutCounters {
                    subject: Subject::Targets,
                    kind: CounterKind::PlusOne,
                    amount: AmountValue::SourcePower,
                },
                Instruction::AddCreatureTypes {
                    subject: Subject::Targets,
                    types: &["Mutant"],
                },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::When {
                guard: StepGuard::YourTurn,
                event: &TriggerCondition::BattlefieldDeparture(DepartureRule {
                    subtypes: &["Mutant"],
                    relation: CastRelation::You,
                    ..DepartureRule::DIES
                }),
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::Draw(
                PlayerSet::Controller,
                AmountValue::DeathEventPower,
            )],
        },
    ],
    ..CardRules::EMPTY
};
