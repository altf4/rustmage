pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ReturnDeath(
            ReturnDeathFilter::ControlledCreatureWithoutKeyword(Keywords::FLYING),
        ),
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnDeathCardWithCounters {
            under_controller: false,
            tapped: false,
            counter: CounterKind::Flying,
            amount: 1,
        }],
    }],
    ..CardRules::EMPTY
};
