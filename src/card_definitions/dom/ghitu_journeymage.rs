pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::When {
            guard: StepGuard::at_least(
                StatValue::Count(CountFilter {
                    subtype: Some("Wizard"),
                    other: true,
                    ..CountFilter::controlled(0)
                }),
                1,
            ),
            event: &TriggerCondition::SelfEnters,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::damage_players(PlayerSet::Opponent, 2)],
    }],
    ..CardRules::EMPTY
};
