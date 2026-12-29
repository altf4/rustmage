pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 3),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::CreatureGroupRecipientScaling {
                filters: &[CreatureFilter::YOURS],
                value: StatValue::SourceEquipmentCount,
                stats: Stats {
                    power: 2,
                    toughness: 0,
                },
            }],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::FirstEquipZeroCost {
                condition: StatValue::Fixed(1),
            }],
        },
    ],

    ..CardRules::EMPTY
};
