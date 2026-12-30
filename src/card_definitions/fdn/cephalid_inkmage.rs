pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::enters(&[Instruction::surveil(3)])],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::StaticRuleGrant(
            KeywordGrant::source(Keywords::CANT_BE_BLOCKED).when(StatValue::AtLeast {
                value: &StatValue::GRAVEYARD_CARDS,
                minimum: 7,
            }),
        )],
    }],
    ..CardRules::EMPTY
};
