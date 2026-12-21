const PENALTY: Stats = Stats {
    power: -2,
    toughness: 0,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Creature)),
    keywords: Keywords::FLASH,
    aura: Some(AuraSpec {
        kinds: 1,
        relation: -1,
        bonus: EquipmentSpec {
            stats: PENALTY,
            keywords: Keywords::NONE,
        },
    }),
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Modify,
        fragments: &[
            StaticAbilityFragment::AttachmentStats(PENALTY),
            StaticAbilityFragment::AttachmentStatsByRecipientStat {
                value: StatValue::AtLeast {
                    value: &StatValue::GraveyardCards,
                    minimum: 7,
                },
                factor: Stats {
                    power: -4,
                    toughness: 0,
                },
            },
        ],
    }],
    ..CardRules::EMPTY
};
