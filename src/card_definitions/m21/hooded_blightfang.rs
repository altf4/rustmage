pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    keywords: Keywords::DEATHTOUCH,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::ControlledCreatureAttacksWithKeyword(Keywords::DEATHTOUCH),
            &[
                Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(1)),
                Instruction::gain_life(1),
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::ControlledDeathtouchCreatureDamagesPlaneswalker,
            &[Instruction::DestroyEventPermanent],
        ),
    ],
    ..CardRules::EMPTY
};
