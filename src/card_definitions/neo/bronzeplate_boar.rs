pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::TRAMPLE,
    activated: &ActivatedAbility::reconfigure(ManaCost {
        generic: 5,
        colored: [0, 0, 0, 0, 0, 0],
    }),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::AttachmentKeywords(Keywords::TRAMPLE),
            StaticAbilityFragment::AttachmentStats(Stats {
                power: 3,
                toughness: 2,
            }),
        ],
    }],
    extras: &CardExtras {
        equipment: Some(EquipmentSpec {
            stats: Stats {
                power: 3,
                toughness: 2,
            },
            keywords: Keywords::TRAMPLE,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
