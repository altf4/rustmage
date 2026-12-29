const LAND_OR_ENTRY: StatValue = StatValue::AtLeast {
    value: &StatValue::Sum(&[
        StatValue::CountAllKinds(CountFilter::controlled(CREATURE_KIND | LAND_KIND)),
        StatValue::LandsEnteredThisTurn,
    ]),
    minimum: 1,
};
const BONUS: ScalingModifier = ScalingModifier::source(LAND_OR_ENTRY, 1, 0);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::REACH,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(
                KeywordGrant::source(Keywords::TRAMPLE).when(LAND_OR_ENTRY),
            ),
            StaticAbilityFragment::ScalingModifier(BONUS),
        ],
    }],
    extras: &CardExtras {
        cost_alternatives: &[ManaCost {
            colored: [0, 0, 0, 1, 0, 0],
            generic: 3,
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
