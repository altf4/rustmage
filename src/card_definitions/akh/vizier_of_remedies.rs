const REDUCE: ReplacementSpec = ReplacementSpec::ReduceControlledCreatureMinusOneCounterPlacement;
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, REDUCE)],
    }],
    extras: &CardExtras {
        replacement_effects: &[REDUCE],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
