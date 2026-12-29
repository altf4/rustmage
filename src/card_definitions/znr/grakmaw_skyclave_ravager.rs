pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    enters: Counters {
        plus_one: 3,
        ..CardRules::EMPTY.enters
    },
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::BattlefieldDeparture(DepartureRule {
                counters: DepartureCounters::Kind(CounterKind::PlusOne),
                ..DepartureRule::YOUR_OTHER_CREATURE_DIES
            }),
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                1,
            )],
        ),
        TriggeredAbility::dies(&[Instruction::CreateSizedToken {
            token: Card(9599),
            size: AmountValue::SourceCounterQuantity(CounterKind::PlusOne),
        }]),
    ],
    ..CardRules::EMPTY
};
