const BONUS: EquipmentSpec = EquipmentSpec {
    stats: Stats {
        power: 0,
        toughness: 0,
    },
    keywords: Keywords::NONE,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(object(2))),
    aura: Some(AuraSpec {
        kinds: 2,
        relation: -1,
        bonus: BONUS,
    }),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttachmentManaBonus(
            ManaProduction::ChoiceStat {
                colors: 16,
                amount: &StatValue::Count(CountFilter {
                    zone: CountZone::Battlefield,
                    relation: -1,
                    kind: 0,
                    exclude: 0,
                    subtype: Some("Elf"),
                    other: false,
                    basic: false,
                    cards_only: false,
                }),
            },
        )],
    }],

    ..CardRules::EMPTY
};
