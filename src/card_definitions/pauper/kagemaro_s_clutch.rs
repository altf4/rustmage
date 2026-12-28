pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Creature)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(ScalingModifier {
            subject: Subject::Attached,
            value: StatValue::ControllerHandSize,
            stats: Stats {
                power: -1,
                toughness: -1,
            },
        })],
    }],

    ..CardRules::EMPTY
};
