const FIRST_STRIKE_AFTER_ANOTHER_KNIGHT: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[StaticAbilityFragment::SourceConditionalKeywords {
        condition: StatValue::OtherSubtypeEnteredThisTurn("Knight"),
        keywords: Keywords::FIRST_STRIKE,
    }],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    static_groups: FIRST_STRIKE_AFTER_ANOTHER_KNIGHT,
    extras: &CardExtras {
        static_ability_groups: FIRST_STRIKE_AFTER_ANOTHER_KNIGHT,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
