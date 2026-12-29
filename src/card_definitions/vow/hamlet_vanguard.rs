const HUMANS: EntryCounterRule = EntryCounterRule {
    guard: StepGuard::Always,
    amount: EntryCounterAmount::Stat(StatValue::Count(CountFilter {
        zone: CountZone::Battlefield,
        relation: 0,
        kind: 0,
        exclude: 0,
        subtype: Some("Human"),
        basic: false,
        other: true,
        cards_only: true,
    })),
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Ward,
        targets: TargetPlan::NONE,
        program: &[Instruction::counter_unless_pay(CounterSubject::Related, 2)],
    }],
    extras: &CardExtras {
        entry_counter_rules: &[HUMANS; 2],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
