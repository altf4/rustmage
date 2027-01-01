pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEnters,
        &[Instruction::create_tokens(Card(5412), 2)],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(
            ScalingModifier::attached_creature(
                StatValue::Count(CountFilter {
                    subtype: Some("Wolf"),
                    ..CountFilter::controlled(0)
                }),
                1,
                1,
            ),
        )],
    }],
    ..CardRules::EMPTY
};
