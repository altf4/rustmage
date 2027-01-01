pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[
            Instruction::create_tokens(Card::from_catalogue_id(19452), 1),
            Instruction::IfCoinFlipWon { skip: 1 },
            Instruction::Skip(1),
            Instruction::DamageSource(2),
        ],
    )],
    ..CardRules::EMPTY
};
