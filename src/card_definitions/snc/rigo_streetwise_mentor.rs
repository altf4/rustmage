pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttackPlayerOrPlaneswalkerWithPowerAtMost(1),
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
    }],
    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::Shield, 1)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
