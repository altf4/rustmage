const ABILITIES: Keywords = Keywords::FLYING.union(Keywords::FIRST_STRIKE);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: ABILITIES,
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::attachment_stats(4, 4),
            StaticAbilityFragment::AttachmentKeywords(ABILITIES),
        ],
    }],
    extras: &CardExtras {
        bestow: Some((
            Card::from_catalogue_id(19734),
            ManaCost::with_symbols(5, &[ChoiceColor::White; 2]),
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
