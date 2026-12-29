pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::ScheduleStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::Any,
            ability: 1,
        }]),
        TriggeredAbility::untargeted(TriggerCondition::Reflexive, &[Instruction::draw(1)]),
    ],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(0, 2)],
    }],

    ..CardRules::EMPTY
};
