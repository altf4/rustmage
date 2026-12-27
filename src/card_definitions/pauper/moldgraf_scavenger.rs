const BONUSES: &[ScalingModifier] = &[ScalingModifier {
    subject: Subject::Source,
    value: StatValue::AtLeast {
        value: &StatValue::CONTROLLER_GRAVEYARD_CARD_TYPES,
        minimum: 4,
    },
    stats: Stats {
        power: 3,
        toughness: 0,
    },
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(0, BONUSES[0])],
    }],
    extras: &CardExtras {
        scaling_modifiers: BONUSES,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
