// Complete printed behavior reviewed against full pinned Oracle and XMage bodies.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfAttacksWhileSaddled,
        &[Instruction::create_tokens(Card(5302), 1)],
    )],
    activated: &[ActivatedAbility::saddle::<1>()],
    ..CardRules::EMPTY
};
