pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfAttacksWhileSaddled,
        &[Instruction::create_tokens(Card(5322), 1)],
    )],
    activated: &[ActivatedAbility::saddle::<2>()],
    keywords: Keywords::VIGILANCE,
    ..CardRules::EMPTY
};
