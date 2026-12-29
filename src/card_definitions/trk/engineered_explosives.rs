// Complete pinned Oracle and XMage: Sunburst counts colors spent, and source
// charge counters remain available as last-known information after sacrifice.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        x_symbols: 1,
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::ColorsSpentKind(CounterKind::Charge),
        }],
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(generic(2))
        },
        &[Instruction::DestroyManaValueExactly {
            kinds: PERMANENT_KINDS & !LAND_KIND,
            excluded: LAND_KIND,
            amount: AmountValue::SourceCounterQuantity(CounterKind::Charge),
        }],
    )],
    ..CardRules::EMPTY
};
