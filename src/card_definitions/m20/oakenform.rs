pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Creature)),
    aura: Some(AuraSpec {
        kinds: 1,
        relation: -1,
        bonus: EquipmentSpec {
            stats: Stats {
                power: 3,
                toughness: 3,
            },
            keywords: Keywords::NONE,
        },
    }),
    ..CardRules::EMPTY
};
