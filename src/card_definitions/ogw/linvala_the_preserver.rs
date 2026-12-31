pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                event: &TriggerCondition::SelfEnters,
                guard: StepGuard::exactly(StatValue::ControllerHasMostLife, 0),
            },
            &[Instruction::gain_life(5)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                event: &TriggerCondition::SelfEnters,
                guard: StepGuard::OpponentControlsMoreCreatures,
            },
            &[Instruction::create_tokens(Card(5313), 1)],
        ),
    ],
    ..CardRules::EMPTY
};
