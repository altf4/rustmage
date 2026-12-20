const BONUS: ReplacementSpec = ReplacementSpec::ControlledColorOrKindDamageToOpponentPlus {
    colors: 8,
    kinds: 0,
    amount: 2,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, BONUS)],
    }],
    extras: &CardExtras {
        replacement_effects: &[BONUS],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
