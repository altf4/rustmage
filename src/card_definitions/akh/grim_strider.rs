// Direct typed behavior from pinned Oracle and XMage sources.
const HAND_PENALTY: ScalingModifier = ScalingModifier {
    subject: Subject::Source,
    value: StatValue::ControllerHandSize,
    stats: Stats {
        power: -1,
        toughness: -1,
    },
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),

    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(0, HAND_PENALTY)],
    }],
    extras: &CardExtras {
        scaling_modifiers: &[HAND_PENALTY],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
