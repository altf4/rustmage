pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::attachment_stats(2, 2)],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::AttachmentConditionalBonus {
                condition: StatValue::Sum(&[
                    StatValue::HasColor {
                        filter: CountFilter::controlled(0),
                        color: ChoiceColor::White,
                    },
                    StatValue::HasColor {
                        filter: CountFilter::controlled(0),
                        color: ChoiceColor::Black,
                    },
                ]),
                bonus: EquipmentSpec {
                    stats: Stats {
                        power: 0,
                        toughness: 0,
                    },
                    keywords: Keywords::FIRST_STRIKE,
                },
            }],
        },
    ],

    ..CardRules::EMPTY
};
