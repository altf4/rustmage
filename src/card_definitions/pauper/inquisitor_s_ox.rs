const BONUSES: &[ScalingModifier] = &[ScalingModifier {
    subject: Subject::Source,
    value: StatValue::AtLeast {
        value: &StatValue::CONTROLLER_GRAVEYARD_CARD_TYPES,
        minimum: 4,
    },
    stats: Stats {
        power: 1,
        toughness: 0,
    },
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::ScalingModifier(0, BONUSES[0]),
            StaticAbilityFragment::SourceConditionalKeywords {
                condition: StatValue::AtLeast {
                    value: &StatValue::CONTROLLER_GRAVEYARD_CARD_TYPES,
                    minimum: 4,
                },
                keywords: Keywords::VIGILANCE,
            },
        ],
    }],
    extras: &CardExtras {
        scaling_modifiers: BONUSES,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
