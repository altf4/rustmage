pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfAttacks,
            guard: StepGuard::at_least(StatValue::ControlledTotalCreaturePower, 8),
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::grant_group(
            BattlefieldGroup::YOUR_CREATURES,
            Keywords::TRAMPLE,
        )],
    }],
    ..CardRules::EMPTY
};
