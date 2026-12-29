pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OnlyBlockedByCreaturesOfSubtype(
            "Rogue",
        )],
    }],
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(1, &[ChoiceColor::Blue, ChoiceColor::Black]),
            ManaCost::with_symbols(1, &[ChoiceColor::Black; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
