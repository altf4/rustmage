pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::AttachmentConditionalBonus {
                condition: StatValue::AttachedPermanentOfKinds(ENCHANTMENT_KIND),
                bonus: EquipmentSpec {
                    stats: Stats {
                        power: 0,
                        toughness: 0,
                    },
                    keywords: Keywords::DOUBLE_STRIKE,
                },
            },
            StaticAbilityFragment::PreventDamageByAttachedUnlessKinds(ENCHANTMENT_KIND),
        ],
    }],
    ..CardRules::EMPTY
};
