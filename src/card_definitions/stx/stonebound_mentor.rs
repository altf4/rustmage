pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::CardsLeaveGraveyard(0),
        &[Instruction::scry(1)],
    )],
    ..CardRules::EMPTY
};
