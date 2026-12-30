const LANDS: StatExpr = StatExpr {
    value: StatValue::CONTROLLER_LANDS,
    multiplier: 1,
    offset: 0,
};
const STATS: DynamicStats = DynamicStats {
    power: Some(LANDS),
    toughness: Some(LANDS),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Cda,
            fragments: &[StaticAbilityFragment::DynamicStats(STATS)],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Type,
            fragments: &[
                StaticAbilityFragment::ControlledNontokenCreaturesGainLandType(
                    BasicLandType::Forest,
                ),
            ],
        },
    ],
    ..CardRules::EMPTY
};
