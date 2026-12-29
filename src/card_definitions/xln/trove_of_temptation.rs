pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::RequireAnAttackAgainstControllerOrPlaneswalker],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_END_STEP,
        &[Instruction::create_tokens(Card::from_catalogue_id(5302), 1)],
    )],
    ..CardRules::EMPTY
};
