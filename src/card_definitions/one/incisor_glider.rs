pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::Expression {
                value: StatValue::OpponentPoisonCounters,
                minimum: Some(3),
                maximum: None,
            },
            event: &TriggerCondition::SelfAttacks,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::grow_group(
            BattlefieldGroup::YOUR_CREATURES,
            1,
            1,
        )],
    }],
    ..CardRules::EMPTY
};
