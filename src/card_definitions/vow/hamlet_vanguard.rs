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
        program: &[Instruction::CounterUnlessPay {
            cost: generic(2),
            subject: CounterSubject::Related,
            exile: false,
            unpaid_skip: 0,
        }],
    }],
    extras: &CardExtras {
        entry_counter_rules: &[HUMANS; 2],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
