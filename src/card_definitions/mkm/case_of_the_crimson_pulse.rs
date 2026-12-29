pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::discard(1), Instruction::draw(2)]),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::SourceUnsolved(&StepGuard::at_most(
                    StatValue::ControllerHandSize,
                    0,
                )),
                event: &TriggerCondition::YOUR_END_STEP,
            },
            &[Instruction::SolveSource],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::When {
                guard: StepGuard::SourceSolved,
                event: &TriggerCondition::YOUR_UPKEEP,
            },
            &[
                Instruction::discard_hand(PlayerSet::Controller),
                Instruction::draw(2),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
