pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfBargained,
        &[
            Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(3)),
            Instruction::gain_life(3),
        ],
    )],
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        bargain_reduction: Some(0),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
