pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfEnters,
            guard: StepGuard::OpponentLostLife,
        },
        targets: TargetPlan::up_to(1, object(1 | PLANESWALKER_KIND)),
        program: &[Instruction::Damage(AmountValue::Stat(StatValue::Count(
            CountFilter {
                subtype: Some("Vampire"),
                ..CountFilter::controlled(0)
            },
        )))],
    }],
    ..CardRules::EMPTY
};
