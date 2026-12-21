const BONUS: EquipmentSpec = EquipmentSpec {
    stats: Stats {
        power: 3,
        toughness: 3,
    },
    keywords: Keywords::REACH,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Creature)),
    aura: Some(AuraSpec {
        kinds: 1,
        relation: -1,
        bonus: BONUS,
    }),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::AttachedSubtype("Giant"),
            StaticAbilityFragment::AttachmentKeywords(BONUS.keywords),
            StaticAbilityFragment::AttachmentStats(BONUS.stats),
        ],
    }],
    extras: &CardExtras {
        attached_subtype: Some("Giant"),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
