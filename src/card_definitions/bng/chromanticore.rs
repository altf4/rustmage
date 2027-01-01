const ABILITIES: Keywords = Keywords::FLYING
    .union(Keywords::FIRST_STRIKE)
    .union(Keywords::VIGILANCE)
    .union(Keywords::TRAMPLE)
    .union(Keywords::LIFELINK);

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
            Card(19594),
            ManaCost::with_symbols(
                2,
                &[
                    ChoiceColor::White,
                    ChoiceColor::Blue,
                    ChoiceColor::Black,
                    ChoiceColor::Red,
                    ChoiceColor::Green,
                ],
            ),
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
