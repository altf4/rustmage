pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            event: &TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
            guard: StepGuard::Expression {
                value: StatValue::Count(CountFilter::controlled(16)),
                minimum: Some(3),
                maximum: None,
            },
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::mill(PlayerSet::DamagedPlayer, 4)],
    }],
    ..CardRules::EMPTY
};
