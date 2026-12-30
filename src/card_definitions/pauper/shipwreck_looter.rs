pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfEnters,
            guard: StepGuard::Attacked,
        },
        &[
            Instruction::may(2),
            Instruction::draw(1),
            Instruction::discard(1),
        ],
    )],
    ..CardRules::EMPTY
};
