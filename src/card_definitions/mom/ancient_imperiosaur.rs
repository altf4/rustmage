// Directly authored from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Ward,
        targets: TargetPlan::NONE,
        program: &[Instruction::counter_unless_pay(CounterSubject::Related, 2)],
    }],
    extras: &CardExtras {
        has_convoke: true,
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::PerConvokingCreature(2),
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
