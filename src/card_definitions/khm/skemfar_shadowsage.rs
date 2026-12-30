pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
    triggers: &[TriggeredAbility::enters(&[Instruction::modal(&[
        SpellMode::untargeted(
            "Opponent loses life",
            &[Instruction::LoseLife(
                PlayerSet::Opponent,
                AmountValue::Stat(StatValue::LargestControlledCreatureTypeGroup),
            )],
        ),
        SpellMode::untargeted(
            "Gain life",
            &[Instruction::GainLife(
                PlayerSet::Controller,
                AmountValue::Stat(StatValue::LargestControlledCreatureTypeGroup),
            )],
        ),
    ])])],
    ..CardRules::EMPTY
};
