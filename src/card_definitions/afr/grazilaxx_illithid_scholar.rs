pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::ControlledCreatureBecomesBlocked,
            &[Instruction::may(1), Instruction::ReturnEventPermanentToHand],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_CREATURES_COMBAT_DAMAGE_TO_PLAYER_ONCE,
            &[Instruction::draw(1)],
        ),
    ],

    ..CardRules::EMPTY
};
