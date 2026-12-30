pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttachedCreatureAttacksEachCombat],
    }],
    triggers: &[TriggeredAbility::on_departure(
        DepartureRule::ENCHANTED_PERMANENT_DIES,
        &[Instruction::ReturnDepartedSourceTransformedUnderControl],
    )],
    extras: &CardExtras::TRANSFORMING,
    ..CardRules::EMPTY
};
