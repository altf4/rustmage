const WHOLE_BATCH: ReplacementSpec = ReplacementSpec::MayReplaceTokensWithOneOf(&[
    Card::from_catalogue_id(7237),
    Card::from_catalogue_id(7238),
]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, WHOLE_BATCH)],
    }],
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost {
                generic: 0,
                colored: [0, 0, 0, 1, 2, 0],
            },
            ManaCost {
                generic: 0,
                colored: [1, 0, 0, 1, 1, 0],
            },
            ManaCost {
                generic: 0,
                colored: [0, 0, 0, 0, 3, 0],
            },
        ],
        replacement_effects: &[WHOLE_BATCH],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
