// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AuraEnchantedCantAttackController],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_END_STEP,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::RememberCount(AmountValue::Stat(StatValue::Count(CountFilter {
                subtype: Some("Aura"),
                ..CountFilter::controlled(0)
            }))),
            Instruction::LoseLife(PlayerSet::Opponent, AmountValue::MovedCount),
            Instruction::GainLife(PlayerSet::Controller, AmountValue::MovedCount),
        ],
    }],
    ..CardRules::EMPTY
};
