const BONUS: EquipmentSpec = EquipmentSpec {
    stats: Stats {
        power: 0,
        toughness: 0,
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
        line: 2,
        first_layer: AbilityLayer::Modify,
        fragments: &[
            StaticAbilityFragment::ScalingModifier(
                0,
                ScalingModifier {
                    subject: Subject::Attached,
                    value: StatValue::Count(CountFilter {
                        zone: CountZone::Battlefield,
                        relation: 0,
                        kind: 1,
                        exclude: 0,
                        subtype: None,
                        basic: false,
                        other: false,
                        cards_only: false,
                    }),
                    stats: Stats {
                        power: 0,
                        toughness: 2,
                    },
                },
            ),
            StaticAbilityFragment::AttachmentConditionalBonus {
                condition: StatValue::AttachedToYourPermanent,
                bonus: EquipmentSpec {
                    stats: Stats {
                        power: 0,
                        toughness: -2,
                    },
                    keywords: Keywords::NONE,
                },
            },
        ],
    }],
    extras: &CardExtras {
        has_convoke: true,
        scaling_modifiers: &[ScalingModifier {
            subject: Subject::Attached,
            value: StatValue::Count(CountFilter {
                zone: CountZone::Battlefield,
                relation: 0,
                kind: 1,
                exclude: 0,
                subtype: None,
                basic: false,
                other: false,
                cards_only: false,
            }),
            stats: Stats {
                power: 0,
                toughness: 2,
            },
        }],
        ..CardExtras::EMPTY
    },

    ..CardRules::EMPTY
};
