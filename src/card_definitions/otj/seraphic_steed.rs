pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfAttacksWhileSaddled,
        &[Instruction::create_tokens(Card(5313), 1)],
    )],
    activated: &[ActivatedAbility::saddle::<4>()],
    keywords: Keywords::LIFELINK.union(Keywords::FIRST_STRIKE),
    ..CardRules::EMPTY
};
