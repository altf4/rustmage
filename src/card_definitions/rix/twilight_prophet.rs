pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Ascend],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(StatValue::HasCitysBlessing, 1),
            event: &TriggerCondition::YOUR_UPKEEP,
        },
        &[Instruction::RevealTopToHandDrainManaValue],
    )],
    ..CardRules::EMPTY
};
