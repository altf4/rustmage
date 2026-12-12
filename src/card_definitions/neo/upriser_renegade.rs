const BOOST: ScalingModifier = ScalingModifier {
    subject: Subject::Source,
    value: StatValue::OtherControlledModifiedCreatures,
    stats: Stats {
        power: 2,
        toughness: 0,
    },
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(0, BOOST)],
    }],
    extras: &CardExtras {
        scaling_modifiers: &[BOOST],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
