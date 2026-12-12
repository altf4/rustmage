const AURA: AuraSpec = AuraSpec {
    kinds: 1,
    relation: -1,
    bonus: EquipmentSpec {
        stats: Stats {
            power: -2,
            toughness: -2,
        },
        keywords: Keywords::NONE,
    },
};
const AURA_GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Modify,
    fragments: &[
        StaticAbilityFragment::AttachmentStats(Stats {
            power: -2,
            toughness: -2,
        }),
        StaticAbilityFragment::AttachmentConditionalBonus {
            condition: StatValue::AttachedPermanentHasSubtype("Vampire"),
            bonus: EquipmentSpec {
                stats: Stats {
                    power: 4,
                    toughness: 4,
                },
                keywords: Keywords::NONE,
            },
        },
    ],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::Creature))),
    aura: Some(AURA),
    static_groups: AURA_GROUPS,
    extras: &CardExtras {
        aura: Some(AURA),
        static_ability_groups: AURA_GROUPS,
        ..CardExtras::EMPTY
    },

    ..CardRules::EMPTY
};
