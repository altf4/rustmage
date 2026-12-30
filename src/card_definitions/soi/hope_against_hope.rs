pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::ScalingModifier(
                ScalingModifier::attached(StatValue::CONTROLLER_CREATURES, 1, 1),
            )],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::AttachmentConditionalBonus {
                condition: StatValue::AttachedPermanentHasSubtype("Human"),
                bonus: EquipmentSpec {
                    stats: Stats {
                        power: 0,
                        toughness: 0,
                    },
                    keywords: Keywords::FIRST_STRIKE,
                },
            }],
        },
    ],
    ..CardRules::EMPTY
};
