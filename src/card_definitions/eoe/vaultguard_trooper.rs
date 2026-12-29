// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(StatValue::CONTROLLER_TAPPED_CREATURES, 2),
            event: &TriggerCondition::YOUR_END_STEP,
        },
        &[
            Instruction::may(2),
            Instruction::discard_hand(PlayerSet::Controller),
            Instruction::draw(2),
        ],
    )],
    ..CardRules::EMPTY
};
