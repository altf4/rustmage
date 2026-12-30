pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::AttachmentKeywords(
                Keywords::FIRST_STRIKE,
            )],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::AttachmentConditionalBonus {
                condition: StatValue::AtLeast {
                    value: &StatValue::GRAVEYARD_CARDS,
                    minimum: 7,
                },
                bonus: EquipmentSpec {
                    stats: Stats {
                        power: 3,
                        toughness: 0,
                    },
                    keywords: Keywords::NONE,
                },
            }],
        },
    ],

    ..CardRules::EMPTY
};
