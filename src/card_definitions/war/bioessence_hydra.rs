pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LoyaltyPlacedOnControlledPlaneswalkers,
        &[Instruction::PutCounters {
            subject: Subject::Source,
            kind: CounterKind::PlusOne,
            amount: AmountValue::CounterPlacementAmount,
        }],
    )],
    extras: &CardExtras {
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::ControlledPlaneswalkerLoyalty,
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
