const THIRTEEN: Instruction = Instruction::LoseGame(PlayerSet::LifeEquals(13));

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[Instruction::modal(&[
            SpellMode::untargeted(
                "Each player with exactly 13 life loses the game, then each player gains 1 life.",
                &[
                    THIRTEEN,
                    Instruction::GainLife(PlayerSet::Each, AmountValue::Fixed(1)),
                ],
            ),
            SpellMode::untargeted(
                "Each player with exactly 13 life loses the game, then each player loses 1 life.",
                &[
                    THIRTEEN,
                    Instruction::LoseLife(PlayerSet::Each, AmountValue::Fixed(1)),
                ],
            ),
        ])],
    )],
    ..CardRules::EMPTY
};
