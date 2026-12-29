const INDESTRUCTIBLE: KeywordGrant =
    KeywordGrant::source(Keywords::INDESTRUCTIBLE).during_your_turn();

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::TRAMPLE,
    static_groups: &[
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Rule,
            fragments: &[
                StaticAbilityFragment::CannotBeTargetedByOpposingSourcesWithoutColor(
                    ChoiceColor::Green,
                ),
            ],
        },
        StaticAbilityGroup {
            line: 3,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::KeywordGrant(INDESTRUCTIBLE)],
        },
    ],
    extras: &CardExtras {
        uncounterable: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
