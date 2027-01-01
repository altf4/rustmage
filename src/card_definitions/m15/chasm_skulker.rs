pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::CardDrawn {
                relation: CastRelation::You,
                ordinal: None,
            },
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                1,
            )],
        ),
        TriggeredAbility::on_departure(
            DepartureRule {
                subject: DepartureSubject::SelfOnly,
                ..DepartureRule::DIES
            },
            &[Instruction::CreateTokens {
                players: PlayerSet::Controller,
                token: Card(15991),
                amount: AmountValue::DepartureCounterCount(CounterKind::PlusOne),
                tapped: false,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
