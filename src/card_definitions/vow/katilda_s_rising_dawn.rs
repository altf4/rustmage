const BONUS: EquipmentSpec = EquipmentSpec {
    stats: Stats {
        power: 0,
        toughness: 0,
    },
    keywords: Keywords::FLYING.union(Keywords::LIFELINK),
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Creature)),
    aura: Some(AuraSpec {
        kinds: 1,
        relation: -1,
        bonus: BONUS,
    }),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::AttachmentKeywords(BONUS.keywords)],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::AttachmentProtectionFromSubtype(
                "Vampire",
            )],
        },
        StaticAbilityGroup {
            line: 3,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::AttachmentStatsBySourceStat {
                value: StatValue::CountUnion(&[
                    CountFilter {
                        zone: CountZone::Battlefield,
                        relation: 0,
                        kind: 0,
                        exclude: 0,
                        subtype: Some("Spirit"),
                        basic: false,
                        other: false,
                        cards_only: false,
                    },
                    CountFilter {
                        zone: CountZone::Battlefield,
                        relation: 0,
                        kind: 32,
                        exclude: 0,
                        subtype: None,
                        basic: false,
                        other: false,
                        cards_only: false,
                    },
                ]),
                factor: Stats {
                    power: 1,
                    toughness: 1,
                },
            }],
        },
    ],
    extras: &CardExtras {
        zone_replacement: Some(ZoneReplacementRule::ExileSelfInsteadOfGraveyard),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
