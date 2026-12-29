pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::BattlefieldDeparture(DepartureRule {
                relation: CastRelation::Opponent,
                ..DepartureRule::CREATURE_DIES
            }),
            &[Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::PlusOne,
                amount: AmountValue::DeathEventPower,
            }],
        ),
        TriggeredAbility::attacks(&[Instruction::may(1), Instruction::TransformSource]),
    ],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
