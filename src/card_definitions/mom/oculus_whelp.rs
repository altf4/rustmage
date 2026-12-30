const CONDITIONAL_DEATH: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[StaticAbilityFragment::SourceConditionalDeathTrigger {
        condition: StatValue::ControlledTransformedPermanents,
        ability: 0,
    }],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::FLYING,
    static_groups: CONDITIONAL_DEATH,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Granted(&TriggerCondition::SelfDies),
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
