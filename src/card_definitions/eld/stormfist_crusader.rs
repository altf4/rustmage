pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[
            Instruction::Draw(PlayerSet::Each, AmountValue::Fixed(1)),
            Instruction::LoseLife(PlayerSet::Each, AmountValue::Fixed(1)),
        ],
    )],
    ..CardRules::EMPTY
};
