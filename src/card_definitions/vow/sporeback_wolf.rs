const OWN_TURN_BONUS: ScalingModifier = ScalingModifier {
    subject: Subject::Source,
    value: StatValue::ControllerTurn,
    stats: Stats {
        power: 0,
        toughness: 2,
    },
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(0, OWN_TURN_BONUS)],
    }],
    extras: &CardExtras {
        scaling_modifiers: &[OWN_TURN_BONUS],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
