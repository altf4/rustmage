pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(2, 1)],
    }],
    extras: &CardExtras {
        bestow: Some((
            Card(19648),
            ManaCost::with_symbols(4, &[ChoiceColor::Black]),
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
