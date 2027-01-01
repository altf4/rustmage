pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::CANT_BE_BLOCKED,
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Modify,
        fragments: &[
            StaticAbilityFragment::attachment_stats(1, 1),
            StaticAbilityFragment::AttachmentRule(Keywords::CANT_BE_BLOCKED),
        ],
    }],
    extras: &CardExtras {
        bestow: Some((
            Card::from_catalogue_id(19616),
            ManaCost::with_symbols(5, &[ChoiceColor::Blue]),
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
