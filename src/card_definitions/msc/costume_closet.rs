pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    enters: Counters {
        plus_one: 2,
        ..CardRules::EMPTY.enters
    },
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(TargetRule::YOUR_CREATURE),
            &[Instruction::MoveCountersFromSource {
                kind: CounterKind::PlusOne,
                amount: AmountValue::Fixed(1),
            }],
        )
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::BattlefieldDeparture(DepartureRule {
            kinds: CREATURE_KIND,
            relation: CastRelation::You,
            modified: true,
            ..DepartureRule::ANY
        }),
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::PlusOne,
            1,
        )],
    )],
    ..CardRules::EMPTY
};
