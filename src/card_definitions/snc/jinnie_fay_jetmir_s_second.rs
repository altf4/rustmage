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
            ManaCost::with_symbols(
                0,
                &[ChoiceColor::Red, ChoiceColor::Green, ChoiceColor::Green],
            ),
            ManaCost::with_symbols(
                0,
                &[ChoiceColor::White, ChoiceColor::Red, ChoiceColor::Green],
            ),
            ManaCost::with_symbols(0, &[ChoiceColor::Green; 3]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
