const LAND_BONUS: ScalingModifier = ScalingModifier {
    subject: Subject::Source,
    value: StatValue::AtLeast {
        value: &StatValue::CONTROLLER_LANDS,
        minimum: 8,
    },
    stats: Stats {
        power: 5,
        toughness: 5,
    },
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::TRAMPLE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(0, LAND_BONUS)],
    }],
    extras: &CardExtras {
        scaling_modifiers: &[LAND_BONUS],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
