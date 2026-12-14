const BONUS: EquipmentSpec = EquipmentSpec {
    stats: Stats {
        power: 2,
        toughness: 2,
    },
    keywords: Keywords::FIRST_STRIKE,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Creature)),
    aura: Some(AuraSpec {
        kinds: 1,
        relation: -1,
        bonus: BONUS,
    }),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::AttachedSubtype("Knight"),
            StaticAbilityFragment::AttachmentKeywords(BONUS.keywords),
            StaticAbilityFragment::AttachmentStats(BONUS.stats),
        ],
    }],
    extras: &CardExtras {
        attached_subtype: Some("Knight"),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
