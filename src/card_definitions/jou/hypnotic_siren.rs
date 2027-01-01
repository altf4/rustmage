pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING,
    static_groups: &[
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Control,
            fragments: &[StaticAbilityFragment::ControlAttached],
        },
        StaticAbilityGroup {
            line: 3,
            first_layer: AbilityLayer::Ability,
            fragments: &[
                StaticAbilityFragment::attachment_stats(1, 1),
                StaticAbilityFragment::AttachmentKeywords(Keywords::FLYING),
            ],
        },
    ],
    extras: &CardExtras {
        bestow: Some((
            Card::from_catalogue_id(19510),
            ManaCost::with_symbols(5, &[ChoiceColor::Blue; 2]),
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
