// A mono- or colorless source is absent from the total and needs only one match.
const BONUSES: &[ScalingModifier] = &[ScalingModifier::source(
    StatValue::AtLeast {
        value: &StatValue::Sum(&[
            StatValue::MulticoloredPermanentsYouControl,
            StatValue::SourceColorCountMatches(ColorCount::Exactly(0)),
            StatValue::SourceColorCountMatches(ColorCount::Exactly(1)),
        ]),
        minimum: 2,
    },
    1,
    1,
)];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::ScalingModifier(BONUSES[0]),
            StaticAbilityFragment::KeywordGrant(KeywordGrant::source(Keywords::FIRST_STRIKE).when(
                StatValue::AtLeast {
                    value: &StatValue::Sum(&[
                        StatValue::MulticoloredPermanentsYouControl,
                        StatValue::SourceColorCountMatches(ColorCount::Exactly(0)),
                        StatValue::SourceColorCountMatches(ColorCount::Exactly(1)),
                    ]),
                    minimum: 2,
                },
            )),
        ],
    }],
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(
            0,
            &[ChoiceColor::White, ChoiceColor::Blue],
        )],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
