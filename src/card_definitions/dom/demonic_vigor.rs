pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(1, 1)],
    }],
    triggers: &[TriggeredAbility::on_departure(
        DepartureRule::ENCHANTED_PERMANENT_DIES,
        &[Instruction::ReturnEventCardToHand],
    )],
    ..CardRules::EMPTY
};
