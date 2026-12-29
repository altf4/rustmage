// Oracle and pinned XMage evidence are recorded in the paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::TRAMPLE,
    extras: &CardExtras {
        web_slinging_cost: Some(ManaCost::with_symbols(
            0,
            &[ChoiceColor::Red, ChoiceColor::Green],
        )),
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::WebSlingingReturnedManaValue,
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
