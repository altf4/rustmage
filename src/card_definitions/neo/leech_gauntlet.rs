pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::LIFELINK,
    activated: &ActivatedAbility::reconfigure(ManaCost {
        generic: 4,
        colored: [0, 0, 0, 0, 0, 0],
    }),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::AttachmentKeywords(
            Keywords::LIFELINK,
        )],
    }],
    extras: &CardExtras {
        equipment: Some(EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::LIFELINK,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
