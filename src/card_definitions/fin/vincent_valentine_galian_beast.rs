pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility::on_departure(
            DepartureRule::OPPOSING_CREATURE_DIES,
            &[Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::PlusOne,
                amount: AmountValue::DeathEventPower,
            }],
        ),
        TriggeredAbility::attacks(&[Instruction::may(1), Instruction::TransformSource]),
    ],
    extras: &CardExtras::TRANSFORMING,
    ..CardRules::EMPTY
};
