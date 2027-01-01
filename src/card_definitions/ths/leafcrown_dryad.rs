pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::REACH,
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::attachment_stats(2, 2),
            StaticAbilityFragment::AttachmentKeywords(Keywords::REACH),
        ],
    }],
    extras: &CardExtras {
        bestow: Some((
            Card::from_catalogue_id(19781),
            ManaCost::with_symbols(3, &[ChoiceColor::Green]),
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
