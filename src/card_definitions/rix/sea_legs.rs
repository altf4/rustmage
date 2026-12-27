// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Creature)),
    keywords: Keywords::FLASH,
    aura: Some(AuraSpec {
        kinds: 1,
        relation: -1,
        bonus: EquipmentSpec {
            stats: Stats {
                power: -2,
                toughness: 0,
            },
            keywords: Keywords::NONE,
        },
    }),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[
            StaticAbilityFragment::AttachmentStats(Stats {
                power: -2,
                toughness: 0,
            }),
            StaticAbilityFragment::AttachmentConditionalBonus {
                condition: StatValue::AttachedPermanentHasSubtype("Pirate"),
                bonus: EquipmentSpec {
                    stats: Stats {
                        power: 2,
                        toughness: 2,
                    },
                    keywords: Keywords::NONE,
                },
            },
        ],
    }],
    ..CardRules::EMPTY
};
