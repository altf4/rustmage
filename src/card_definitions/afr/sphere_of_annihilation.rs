pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[
            Instruction::ExileSourceAndMatchingBattlefieldAndGraveyards {
                kinds: CREATURE_KIND | PLANESWALKER_KIND,
                maximum: AmountValue::SourceCounterQuantity(CounterKind::Void),
            },
        ],
    )],
    extras: &CardExtras {
        x_symbols: 1,
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::ChosenX(CounterKind::Void),
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
