const AURA: AuraSpec = AuraSpec {
    kinds: 1 | 16,
    relation: -1,
    bonus: EquipmentSpec {
        stats: Stats {
            power: 0,
            toughness: 0,
        },
        keywords: Keywords::NONE,
    },
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(object(1 | 16))),
    aura: Some(AURA),
    keywords: Keywords::FLASH,
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::RemoveAttachedKeywordsIf {
                condition: StatValue::AttachedPermanentIsCreature,
                keywords: Keywords::FLYING,
            },
            StaticAbilityFragment::AttachmentConditionalBonus {
                condition: StatValue::AttachedPermanentIsCreature,
                bonus: EquipmentSpec {
                    stats: Stats {
                        power: -3,
                        toughness: 0,
                    },
                    keywords: Keywords::NONE,
                },
            },
        ],
    }],
    extras: &CardExtras {
        aura: Some(AURA),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
