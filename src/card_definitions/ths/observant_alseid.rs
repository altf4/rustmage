pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::VIGILANCE,
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::attachment_stats(2, 2),
            StaticAbilityFragment::AttachmentKeywords(Keywords::VIGILANCE),
        ],
    }],
    extras: &CardExtras {
        bestow: Some((
            Card::from_catalogue_id(19799),
            ManaCost::with_symbols(4, &[ChoiceColor::White]),
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
