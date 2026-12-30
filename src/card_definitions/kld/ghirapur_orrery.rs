pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AdditionalLandPlaysForEachPlayer(1)],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::ActiveHandEmpty,
            event: &TriggerCondition::EACH_UPKEEP,
        },
        &[Instruction::Draw(PlayerSet::Active, AmountValue::Fixed(3))],
    )],
    ..CardRules::EMPTY
};
