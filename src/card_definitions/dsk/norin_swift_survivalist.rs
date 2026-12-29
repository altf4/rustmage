pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::CANT_BLOCK,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ControlledCreatureBecomesBlocked,
        &[
            Instruction::may_if(OptionalCondition::EventPermanentOnBattlefield, 1),
            Instruction::ExileEventPermanentPlayThisTurn,
        ],
    )],
    ..CardRules::EMPTY
};
