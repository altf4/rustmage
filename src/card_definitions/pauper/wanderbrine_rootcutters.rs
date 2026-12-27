pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CannotBeBlockedByCreaturesOfColor(16)],
    }],
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost {
                generic: 2,
                colored: [0, 1, 1, 0, 0, 0],
            },
            ManaCost {
                generic: 2,
                colored: [0, 0, 2, 0, 0, 0],
            },
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
