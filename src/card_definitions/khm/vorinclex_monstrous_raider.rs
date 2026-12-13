const HALF: ReplacementSpec = ReplacementSpec::HalveCountersPlacedByOpponents;
const DOUBLE: ReplacementSpec = ReplacementSpec::DoubleCountersPlacedByController {
    condition: StatValue::Fixed(1),
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::TRAMPLE.union(Keywords::HASTE),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::Replacement(0, DOUBLE)],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::Replacement(1, HALF)],
        },
    ],
    extras: &CardExtras {
        replacement_effects: &[DOUBLE, HALF],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
