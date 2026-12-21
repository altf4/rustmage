pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost {
                colored: [0, 0, 0, 1, 3, 0],
                generic: 0,
            },
            ManaCost {
                colored: [0, 0, 0, 2, 2, 0],
                generic: 0,
            },
            ManaCost {
                colored: [0, 0, 0, 3, 1, 0],
                generic: 0,
            },
            ManaCost {
                colored: [0, 0, 0, 4, 0, 0],
                generic: 0,
            },
        ],
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::CannotBeBlockedBySubtype("Knight"),
            StaticAbilityFragment::CannotBeBlockedBySubtype("Wall"),
        ],
    }],
    ..CardRules::EMPTY
};
