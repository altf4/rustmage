pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    keywords: Keywords::REACH,
    activated: &ActivatedAbility::reconfigure(generic(4)),
    extras: &CardExtras {
        equipment: Some(EquipmentSpec {
            stats: Stats {
                power: 1,
                toughness: 4,
            },
            keywords: Keywords::REACH,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
