pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            kinds: CREATURE_KIND | LAND_KIND,
            relation: CastRelation::You,
            subject: DepartureSubject::OtherOrSourceKinds(LAND_KIND),
            ..DepartureRule::DIES
        }),
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::put_counters(
            Subject::Targets,
            CounterKind::PlusOne,
            1,
        )],
    }],
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(1, &[ChoiceColor::Black, ChoiceColor::Green]),
            ManaCost::with_symbols(1, &[ChoiceColor::Black; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
