pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            event: &TriggerCondition::SourceCombatDamageToPlayer,
            guard: StepGuard::Expression {
                value: StatValue::ControllerHandSize,
                minimum: None,
                maximum: Some(0),
            },
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::DiscardRandom(PlayerSet::DamagedPlayer, 1)],
    }],
    ..CardRules::EMPTY
};
