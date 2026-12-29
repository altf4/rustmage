pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Modify,
        fragments: &[
            StaticAbilityFragment::ScalingModifier(ScalingModifier::attached_creature(
                StatValue::Count(CountFilter::controlled(CREATURE_KIND)),
                0,
                2,
            )),
            StaticAbilityFragment::AttachmentConditionalBonus {
                condition: StatValue::AttachedToYourPermanent,
                bonus: EquipmentSpec {
                    stats: Stats {
                        power: 0,
                        toughness: -2,
                    },
                    keywords: Keywords::NONE,
                },
            },
        ],
    }],
    extras: &CardExtras {
        has_convoke: true,
        ..CardExtras::EMPTY
    },

    ..CardRules::EMPTY
};
