pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfBecomesUntapped,
        &[
            Instruction::discard_from(PlayerSet::Opponent, AmountValue::Fixed(1)),
            Instruction::mill(PlayerSet::Opponent, 1),
        ],
    )],
    ..CardRules::EMPTY
};
