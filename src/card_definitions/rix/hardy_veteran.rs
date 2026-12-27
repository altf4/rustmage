// Direct typed rules from the pinned Oracle and XMage sources.
const OWN_TURN: ScalingModifier = ScalingModifier {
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
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(0, OWN_TURN)],
    }],
    extras: &CardExtras {
        scaling_modifiers: &[OWN_TURN],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
