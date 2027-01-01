pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::MENACE,
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::attachment_stats(3, 3),
            StaticAbilityFragment::AttachmentKeywords(Keywords::MENACE),
        ],
    }],
    extras: &CardExtras {
        bestow: Some((
            Card::from_catalogue_id(19814),
            ManaCost::with_symbols(6, &[ChoiceColor::Red]),
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
