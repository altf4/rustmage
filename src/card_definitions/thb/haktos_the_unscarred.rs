const GROUPS: &[StaticAbilityGroup] = &[
    StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttacksEachCombat],
    },
    StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ProtectionExceptChosenManaValue],
    },
];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 1),
    static_groups: GROUPS,
    extras: &CardExtras {
        static_ability_groups: GROUPS,
        entry_choice: Some(EntryChoiceKind::RandomNumberRange {
            minimum: 2,
            maximum: 4,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
