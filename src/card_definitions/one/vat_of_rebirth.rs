pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            kinds: 1 | 16,
            relation: CastRelation::You,
            subject: DepartureSubject::Other,
            ..DepartureRule::DIES
        }),
        targets: TargetPlan::NONE,
        program: &[Instruction::put_counters(
            Subject::Source,
            CounterKind::Oil,
            1,
        )],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            colored: [0, 0, 1, 0, 0, 0],
            generic: 2,
            mana_component: true,
            tap: true,
            remove: Some((Some(CounterKind::Oil), 4)),
            ..ActivationCost::ZERO
        },
        cycling: false,
        exhaust: false,
        guard: ActivationGuard::Always,
        once_per_turn: false,
        origin: ActivationOrigin::Battlefield,
        sorcery: true,
        targets: one(TargetRule::in_your_graveyard(1)),
        program: &[Instruction::return_targets(ReturnSpec::OWNER)],
    }],
    ..CardRules::EMPTY
};
