pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(
            ScalingModifier::attached_creature(
                StatValue::Count(CountFilter {
                    other: true,
                    ..CountFilter::battlefield(CastRelation::Any, ENCHANTMENT_KIND)
                }),
                2,
                2,
            ),
        )],
    }],

    ..CardRules::EMPTY
};
