const BONUS: EquipmentSpec = EquipmentSpec {
    stats: Stats {
        power: -2,
        toughness: -2,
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
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[
            StaticAbilityFragment::AttachmentStats(BONUS.stats),
            StaticAbilityFragment::AttachmentStatsBySourceStat {
                value: StatValue::AttachedPermanentOfKinds(32),
                factor: Stats {
                    power: 4,
                    toughness: 4,
                },
            },
        ],
    }],
    ..CardRules::EMPTY
};
