const BONUS: Stats = Stats {
    power: 2,
    toughness: -1,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Creature)),
    aura: Some(AuraSpec {
        kinds: 1,
        relation: -1,
        bonus: EquipmentSpec {
            stats: BONUS,
            keywords: Keywords::NONE,
        },
    }),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::AttachmentStats(BONUS)],
    }],
    extras: &CardExtras {
        escape_cost: Some((
            ManaCost {
                generic: 2,
                colored: [0, 0, 1, 0, 0, 0],
            },
            2,
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
