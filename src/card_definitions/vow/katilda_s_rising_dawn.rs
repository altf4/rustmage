pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::AttachmentKeywords(Keywords::FLYING.union(Keywords::LIFELINK)),
            StaticAbilityFragment::AttachmentProtectionFromSubtype("Vampire"),
            StaticAbilityFragment::AttachmentStatsBySourceStat {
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
            },
        ],
    }],
    extras: &CardExtras {
        zone_replacement: Some(ZoneReplacementRule::ExileSelfInsteadOfGraveyard),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
