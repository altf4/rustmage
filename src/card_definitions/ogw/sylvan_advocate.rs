const SIX_LANDS: StatValue = StatValue::AtLeast {
    value: &StatValue::CONTROLLER_LANDS,
    minimum: 6,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::VIGILANCE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[
            StaticAbilityFragment::ScalingModifier(ScalingModifier::source(SIX_LANDS, 2, 2)),
            StaticAbilityFragment::CreatureGroupScaling {
                filters: &[CreatureFilter {
                    required_kinds: LAND_KIND,
                    ..CreatureFilter::OTHER_YOURS
                }],
                value: SIX_LANDS,
                stats: Stats {
                    power: 2,
                    toughness: 2,
                },
            },
        ],
    }],
    ..CardRules::EMPTY
};
