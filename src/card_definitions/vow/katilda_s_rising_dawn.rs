pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::AttachmentKeywords(Keywords::FLYING.union(Keywords::LIFELINK)),
            StaticAbilityFragment::AttachmentProtectionFromSubtype("Vampire"),
            StaticAbilityFragment::ScalingModifier(ScalingModifier::attached_creature(
                StatValue::CountUnion(&[
                    CountFilter {
                        subtype: Some("Spirit"),
                        ..CountFilter::controlled(0)
                    },
                    CountFilter::controlled(ENCHANTMENT_KIND),
                ]),
                1,
                1,
            )),
        ],
    }],
    extras: &CardExtras {
        zone_replacement: Some(ZoneReplacementRule::ExileSelfInsteadOfGraveyard),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
