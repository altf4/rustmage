pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(
                StatValue::Count(CountFilter {
                    subtype: Some("Chandra"),
                    ..CountFilter::controlled(PLANESWALKER_KIND)
                }),
                1,
            ),
            event: &TriggerCondition::SelfAttacks,
        },
        targets: one(TargetRule::Any),
        program: &[Instruction::damage(2)],
    }],
    ..CardRules::EMPTY
};
