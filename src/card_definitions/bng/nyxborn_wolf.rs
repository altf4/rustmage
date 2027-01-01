pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(3, 1)],
    }],
    extras: &CardExtras {
        bestow: Some((
            Card(19656),
            ManaCost::with_symbols(4, &[ChoiceColor::Green]),
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
