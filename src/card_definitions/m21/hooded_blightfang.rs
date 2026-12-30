pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    keywords: Keywords::DEATHTOUCH,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::ControlledCreatureAttacksWithKeyword(Keywords::DEATHTOUCH),
            &[Instruction::lose_and_gain_life(1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::ControlledDeathtouchCreatureDamagesPlaneswalker,
            &[Instruction::destroy_permanent(Subject::DamageRecipient)],
        ),
    ],
    ..CardRules::EMPTY
};
