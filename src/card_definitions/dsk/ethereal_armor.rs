pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::ScalingModifier(ScalingModifier::attached_creature(
                StatValue::Count(CountFilter::controlled(ENCHANTMENT_KIND)),
                1,
                1,
            )),
            StaticAbilityFragment::AttachmentKeywords(Keywords::FIRST_STRIKE),
        ],
    }],
    ..CardRules::EMPTY
};
