const PREVENT: ReplacementSpec =
    ReplacementSpec::PreventSelfDamageAndRemoveCounterIfPresent(CounterKind::PlusOne);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    enters: Counters {
        plus_one: 3,
        ..CardRules::EMPTY.enters
    },
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, PREVENT)],
    }],
    extras: &CardExtras {
        replacement_effects: &[PREVENT],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
