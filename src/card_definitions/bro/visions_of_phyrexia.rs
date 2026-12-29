pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_UPKEEP,
            &[Instruction::exile_and_play_this_turn(1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::NoCardPlayedFromExileThisTurn,
                event: &TriggerCondition::YOUR_END_STEP,
            },
            &[Instruction::create_tapped_tokens(
                Card::from_catalogue_id(6972),
                1,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
