pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::NONE,
        program: &[Instruction::DrawScaled(
            PlayerSet::Controller,
            AmountValue::SourceCounterQuantity(CounterKind::Oil),
        )],
    }],
    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::Oil, 1)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
