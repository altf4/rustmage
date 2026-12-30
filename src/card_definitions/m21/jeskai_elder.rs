pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[
        TriggeredAbility::PROWESS,
        TriggeredAbility::untargeted(
            TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
            &[
                Instruction::may(2),
                Instruction::draw(1),
                Instruction::discard(1),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
