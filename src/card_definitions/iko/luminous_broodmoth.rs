pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ReturnDeath(
            ReturnDeathFilter::ControlledCreatureWithoutKeyword(Keywords::FLYING),
        ),
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnFromDeath(
            ReturnSpec::OWNER.with_counter(CounterKind::Flying, 1),
        )],
    }],
    ..CardRules::EMPTY
};
