const BONUS: EquipmentSpec = EquipmentSpec {
    stats: Stats {
        power: -3,
        toughness: -3,
    },
    keywords: Keywords::NONE,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Creature)),
    aura: Some(AuraSpec {
        kinds: 1,
        relation: -1,
        bonus: BONUS,
    }),
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::AttachmentStats(BONUS.stats)],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::AttachmentConditionalBonus {
                condition: StatValue::AttachedPermanentHasSubtype("Zombie"),
                bonus: EquipmentSpec {
                    stats: Stats {
                        power: 6,
                        toughness: 6,
                    },
                    keywords: Keywords::NONE,
                },
            }],
        },
    ],

    ..CardRules::EMPTY
};
