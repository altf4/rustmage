pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfAttacksWithAtLeastOtherCreatures(2),
        &[Instruction::create_tokens(Card(6078), 1)],
    )],
    ..CardRules::EMPTY
};
