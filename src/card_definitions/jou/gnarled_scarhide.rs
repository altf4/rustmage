pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::CANT_BLOCK,
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Modify,
        fragments: &[
            StaticAbilityFragment::attachment_stats(2, 1),
            StaticAbilityFragment::ATTACHED_CANT_BLOCK,
        ],
    }],
    extras: &CardExtras {
        bestow: Some((
            Card::from_catalogue_id(19500),
            ManaCost::with_symbols(3, &[ChoiceColor::Black]),
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
