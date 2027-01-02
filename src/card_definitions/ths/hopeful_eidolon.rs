pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::LIFELINK,
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::attachment_stats(1, 1),
            StaticAbilityFragment::AttachmentKeywords(Keywords::LIFELINK),
        ],
    }],
    extras: &CardExtras {
        bestow: Some((
            Card::from_catalogue_id(19769),
            ManaCost::with_symbols(3, &[ChoiceColor::White]),
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
