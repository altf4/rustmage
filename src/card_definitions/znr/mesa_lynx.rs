const TOUGHNESS: ScalingModifier = ScalingModifier {
    subject: Subject::Source,
    value: StatValue::Not(&StatValue::ControllerTurn),
    stats: Stats {
        power: 0,
        toughness: 2,
    },
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    extras: &CardExtras {
        scaling_modifiers: &[TOUGHNESS],
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(0, TOUGHNESS)],
    }],
    ..CardRules::EMPTY
};
