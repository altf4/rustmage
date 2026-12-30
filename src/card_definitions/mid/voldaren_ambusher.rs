pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfEnters,
            guard: StepGuard::OpponentLostLife,
        },
        targets: TargetPlan::up_to(1, TargetRule::CREATURE_OR_PLANESWALKER),
        program: &[Instruction::damage_amount(AmountValue::Stat(
            StatValue::Count(CountFilter {
                subtype: Some("Vampire"),
                ..CountFilter::controlled(0)
            }),
        ))],
    }],
    ..CardRules::EMPTY
};
