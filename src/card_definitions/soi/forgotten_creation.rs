pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::SKULK,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[
            Instruction::may(2),
            Instruction::Discard {
                players: PlayerSet::Controller,
                amount: DiscardAmount::Hand,
                remember: Some(DiscardResult::Count),
            },
            Instruction::Draw(PlayerSet::Controller, AmountValue::MovedCount),
        ],
    )],
    ..CardRules::EMPTY
};
