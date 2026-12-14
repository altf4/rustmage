const BOOST: Stats = Stats {
    power: 2,
    toughness: 2,
};
const ENCHANT: AuraSpec = AuraSpec {
    kinds: 1,
    relation: -1,
    bonus: EquipmentSpec {
        stats: BOOST,
        keywords: Keywords::NONE,
    },
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Creature)),
    aura: Some(ENCHANT),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[
            StaticAbilityFragment::AttachmentStats(BOOST),
            StaticAbilityFragment::AttachedCreatureAttacksEachCombat,
        ],
    }],
    extras: &CardExtras {
        aura: Some(ENCHANT),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
