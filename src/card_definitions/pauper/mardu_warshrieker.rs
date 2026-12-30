pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfEnters,
            guard: StepGuard::Attacked,
        },
        &[Instruction::AddMana(ManaProduction::Fixed([
            1, 0, 1, 1, 0, 0,
        ]))],
    )],
    ..CardRules::EMPTY
};
