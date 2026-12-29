pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::AttachmentKeywords(
                Keywords::FIRST_STRIKE,
            )],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::ScalingModifier(
                ScalingModifier::attached_creature(
                    StatValue::Count(CountFilter {
                        subtype: Some("Mountain"),
                        ..CountFilter::controlled(LAND_KIND)
                    }),
                    1,
                    0,
                ),
            )],
        },
    ],

    ..CardRules::EMPTY
};
