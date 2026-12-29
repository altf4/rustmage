pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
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
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::ScalingModifier(ScalingModifier::source(
                StatValue::AtLeast {
                    value: &StatValue::Count(CountFilter::in_your_graveyard(INSTANT_OR_SORCERY)),
                    minimum: 2,
                },
                1,
                0,
            )),
            StaticAbilityFragment::KeywordGrant(KeywordGrant::source(Keywords::HASTE).when(
                StatValue::AtLeast {
                    value: &StatValue::Count(CountFilter::in_your_graveyard(INSTANT_OR_SORCERY)),
                    minimum: 2,
                },
            )),
        ],
    }],
    ..CardRules::EMPTY
};
