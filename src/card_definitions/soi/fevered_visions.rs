pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::EACH_END_STEP,
        &[
            Instruction::Draw(PlayerSet::Active, AmountValue::Fixed(1)),
            Instruction::If {
                guard: StepGuard::YourTurn,
                skip: 1,
            },
            Instruction::Skip(2),
            Instruction::If {
                guard: StepGuard::at_least(StatValue::OpponentHandSize, 4),
                skip: 1,
            },
            Instruction::damage_players(PlayerSet::Opponent, 2),
        ],
    )],
    ..CardRules::EMPTY
};
