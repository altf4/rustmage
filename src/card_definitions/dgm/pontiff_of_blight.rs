pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 7),
    triggers: &[TriggeredAbility::EXTORT, TriggeredAbility::GRANTED_EXTORT],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledCreatureTrigger {
            ability: 1,
            other: true,
            nontoken: false,
        }],
    }],
    ..CardRules::EMPTY
};
