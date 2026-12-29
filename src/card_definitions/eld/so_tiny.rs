const PENALTY: Stats = Stats {
    power: -2,
    toughness: 0,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    keywords: Keywords::FLASH,
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Modify,
        fragments: &[
            StaticAbilityFragment::AttachmentStats(PENALTY),
            StaticAbilityFragment::ScalingModifier(ScalingModifier::from_recipient(
                StatValue::AtLeast {
                    value: &StatValue::GRAVEYARD_CARDS,
                    minimum: 7,
                },
                -4,
                0,
            )),
        ],
    }],
    ..CardRules::EMPTY
};
