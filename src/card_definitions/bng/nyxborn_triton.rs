pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(2, 3)],
    }],
    extras: &CardExtras {
        bestow: Some((Card(19654), ManaCost::with_symbols(4, &[ChoiceColor::Blue]))),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
