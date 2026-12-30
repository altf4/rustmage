pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::GiftGiven,
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
