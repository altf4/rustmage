pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::DOUBLE_STRIKE,
    activated: &ActivatedAbility::reconfigure(ManaCost {
        generic: 2,
        colored: [0, 0, 0, 0, 0, 0],
    }),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::AttachmentKeywords(
            Keywords::DOUBLE_STRIKE,
        )],
    }],
    extras: &CardExtras {
        equipment: Some(EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::DOUBLE_STRIKE,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
