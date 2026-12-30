pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::DEATHTOUCH,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::Discard {
            players: PlayerSet::Opponent,
            amount: DiscardAmount::Cards(AmountValue::Fixed(1)),
            remember: Some(DiscardResult::Count),
        },
        Instruction::IfAmountAtLeast {
            value: AmountValue::MovedCount,
            minimum: 1,
            skip: 1,
        },
        Instruction::Skip(1),
        Instruction::gain_life(4),
    ])],
    ..CardRules::EMPTY
};
