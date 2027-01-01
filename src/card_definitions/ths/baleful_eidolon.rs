pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::DEATHTOUCH,
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::attachment_stats(1, 1),
            StaticAbilityFragment::AttachmentKeywords(Keywords::DEATHTOUCH),
        ],
    }],
    extras: &CardExtras {
        bestow: Some((
            Card::from_catalogue_id(19724),
            ManaCost::with_symbols(4, &[ChoiceColor::Black]),
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
