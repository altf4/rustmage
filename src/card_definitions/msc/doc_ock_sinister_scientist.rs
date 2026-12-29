pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    triggers: &[],
    activated: &[],
    enters: Counters {
        plus_one: 0,
        minus_one: 0,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    entry: EntryTapped::Never,
    keywords: Keywords::NONE,
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Base,
            fragments: &[StaticAbilityFragment::BaseStatSetter(BaseStatSetter {
                power: Some(8),
                toughness: Some(8),
                own_turn: false,
                condition: Some(StatValue::AtLeast {
                    value: &StatValue::GRAVEYARD_CARDS,
                    minimum: 8,
                }),
            })],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::KeywordGrant(
                KeywordGrant::source(Keywords::HEXPROOF).when(StatValue::AtLeast {
                    value: &StatValue::Count(CountFilter {
                        subtype: Some("Villain"),
                        other: true,
                        ..CountFilter::controlled(0)
                    }),
                    minimum: 1,
                }),
            )],
        },
    ],
    ..CardRules::EMPTY
};
