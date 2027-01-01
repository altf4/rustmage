pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(1, 2)],
    }],
    extras: &CardExtras {
        bestow: Some((
            Card(19652),
            ManaCost::with_symbols(2, &[ChoiceColor::White]),
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
