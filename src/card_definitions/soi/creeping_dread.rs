pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[
            Instruction::Discard {
                players: PlayerSet::Each,
                amount: DiscardAmount::Cards(AmountValue::Fixed(1)),
                remember: Some(DiscardResult::SharedKinds),
            },
            Instruction::IfDiscardedKinds {
                kinds: u16::MAX,
                skip: 1,
            },
            Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(3)),
        ],
    )],
    ..CardRules::EMPTY
};
