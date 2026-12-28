const BONUSES: &[ScalingModifier] = &[ScalingModifier {
    subject: Subject::Source,
    value: StatValue::AtLeast {
        value: &StatValue::SourceEquipmentCount,
        minimum: 1,
    },
    stats: Stats {
        power: 2,
        toughness: 0,
    },
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::DEATHTOUCH,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::ScalingModifier(0, BONUSES[0]),
            StaticAbilityFragment::SourceConditionalKeywords {
                condition: StatValue::AtLeast {
                    value: &StatValue::SourceEquipmentCount,
                    minimum: 1,
                },
                keywords: Keywords::MENACE,
            },
        ],
    }],
    extras: &CardExtras {
        scaling_modifiers: BONUSES,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
