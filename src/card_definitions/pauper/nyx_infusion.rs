pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[
            StaticAbilityFragment::attachment_stats(-2, -2),
            StaticAbilityFragment::ScalingModifier(ScalingModifier::attached_creature(
                StatValue::AttachedPermanentOfKinds(ENCHANTMENT_KIND),
                4,
                4,
            )),
        ],
    }],
    ..CardRules::EMPTY
};
