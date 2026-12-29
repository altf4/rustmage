pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Granted(&TriggerCondition::YOUR_UPKEEP),
        &[Instruction::sacrifice(
            PlayerSet::Controller,
            SacrificeFilter::CREATURE,
            1,
        )],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::AttachmentTrigger(0)],
    }],
    ..CardRules::EMPTY
};
