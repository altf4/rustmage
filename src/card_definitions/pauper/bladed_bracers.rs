pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::equip(generic(2))],
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::attachment_stats(1, 1)],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::AttachmentConditionalBonus {
                condition: StatValue::Sum(&[
                    StatValue::AttachedPermanentHasSubtype("Human"),
                    StatValue::AttachedPermanentHasSubtype("Angel"),
                ]),
                bonus: EquipmentSpec {
                    stats: Stats {
                        power: 0,
                        toughness: 0,
                    },
                    keywords: Keywords::VIGILANCE,
                },
            }],
        },
    ],

    ..CardRules::EMPTY
};
