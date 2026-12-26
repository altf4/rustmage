const PREVENT: ReplacementSpec =
    ReplacementSpec::PreventSelfDamageAndRemoveCounters(CounterKind::PlusOne);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    extras: &CardExtras {
        x_symbols: 1,
        x_entry_counters: true,
        replacement_effects: &[PREVENT],
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, PREVENT)],
    }],
    ..CardRules::EMPTY
};
