pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    enters: Counters {
        plus_one: 2,
        ..CardRules::EMPTY.enters
    },
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::MoveCountersFromSource {
            kind: CounterKind::PlusOne,
            amount: AmountValue::Fixed(1),
        }],
        sorcery: true,
        once_per_turn: false,
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            kinds: CREATURE_KIND,
            relation: CastRelation::You,
            modified: true,
            ..DepartureRule::ANY
        }),
        targets: TargetPlan::NONE,
        program: &[Instruction::put_counters(
            Subject::Source,
            CounterKind::PlusOne,
            1,
        )],
    }],
    ..CardRules::EMPTY
};
