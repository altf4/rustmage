pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule::CREATURE_DIES),
        targets: TargetPlan::NONE,
        program: &[Instruction::put_counters(
            Subject::Attached,
            CounterKind::PlusOne,
            1,
        )],
    }],

    ..CardRules::EMPTY
};
