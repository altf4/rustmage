const EIGHT_LANDS: StatValue = StatValue::AtLeast {
    value: &StatValue::CONTROLLER_LANDS,
    minimum: 8,
};
const POWER: ScalingModifier = ScalingModifier {
    subject: Subject::Source,
    value: EIGHT_LANDS,
    stats: Stats {
        power: 1,
        toughness: 0,
    },
};
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[
        StaticAbilityFragment::SourceConditionalKeywords {
            condition: EIGHT_LANDS,
            keywords: Keywords::CANT_BE_BLOCKED,
        },
        StaticAbilityFragment::ScalingModifier(0, POWER),
    ],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: GROUPS,
    extras: &CardExtras {
        static_ability_groups: GROUPS,
        scaling_modifiers: &[POWER],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
