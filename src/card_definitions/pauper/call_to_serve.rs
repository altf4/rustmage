const BONUS: EquipmentSpec = EquipmentSpec {
    stats: Stats {
        power: 1,
        toughness: 2,
    },
    keywords: Keywords::FLYING,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Filtered {
        base: &TargetRule::Creature,
        predicate: &TargetPredicate::WithoutColors(4),
    })),
    aura: Some(AuraSpec {
        kinds: 1,
        relation: -1,
        bonus: BONUS,
    }),
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[
                StaticAbilityFragment::AttachmentStats(BONUS.stats),
                StaticAbilityFragment::AttachmentKeywords(BONUS.keywords),
            ],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Type,
            fragments: &[StaticAbilityFragment::AttachedCharacteristics(
                &AttachedCharacteristics {
                    name: None,
                    form: PermanentForm::AddCreatureSubtypes,
                    creature_types: &["Angel"],
                    colors: &[],
                    base: None,
                },
            )],
        },
    ],
    extras: &CardExtras {
        enchant_restriction: Some(EnchantRestriction::WithoutColors(4)),
        ..CardExtras::EMPTY
    },

    ..CardRules::EMPTY
};
