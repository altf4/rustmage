pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    enters: Counters {
        plus_one: 3,
        ..CardRules::EMPTY.enters
    },
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
                kinds: 1,
                relation: CastRelation::You,
                subject: DepartureSubject::Other,
                destinations: &[crate::engine::Zone::Graveyard],
                counters: DepartureCounters::Kind(CounterKind::PlusOne),
                ..DepartureRule::ANY
            }),
            targets: TargetPlan::NONE,
            program: &[Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::PlusOne,
                amount: 1,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateSizedToken {
                token: Card(9599),
                size: AmountValue::SourceCounterQuantity(CounterKind::PlusOne),
            }],
        },
    ],
    ..CardRules::EMPTY
};
