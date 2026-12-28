const ENCHANTED_CREATURE: EquipmentSpec = EquipmentSpec {
    stats: Stats {
        power: 2,
        toughness: 2,
    },
    keywords: Keywords::FLYING,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CreatureOrVehicle { relation: -1 })),
    aura: Some(AuraSpec {
        kinds: 1,
        relation: -1,
        bonus: ENCHANTED_CREATURE,
    }),
    extras: &CardExtras {
        aura_kind_or_subtype: Some("Vehicle"),
        ..CardExtras::EMPTY
    },
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Type,
            fragments: &[StaticAbilityFragment::AttachedCharacteristics(
                &AttachedCharacteristics {
                    name: None,
                    form: PermanentForm::AddCreatureIfVehicle,
                    creature_types: &[],
                    colors: &[],
                    base: None,
                },
            )],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Ability,
            fragments: &[
                StaticAbilityFragment::AttachmentStats(ENCHANTED_CREATURE.stats),
                StaticAbilityFragment::AttachmentKeywords(ENCHANTED_CREATURE.keywords),
            ],
        },
    ],
    ..CardRules::EMPTY
};
