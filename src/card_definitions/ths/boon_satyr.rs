pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    keywords: Keywords::FLASH,
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(4, 2)],
    }],
    extras: &CardExtras {
        bestow: Some((
            Card::from_catalogue_id(19728),
            ManaCost::with_symbols(3, &[ChoiceColor::Green; 2]),
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
