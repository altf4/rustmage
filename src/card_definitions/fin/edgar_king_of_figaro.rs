pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::FirstCoinFlipsHeads],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(
            PlayerSet::Controller,
            AmountValue::Stat(StatValue::Count(CountFilter::controlled(ARTIFACT_KIND))),
        )],
    }],
    ..CardRules::EMPTY
};
