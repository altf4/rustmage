pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfBecomesTapped,
        &[
            Instruction::may(1),
            Instruction::create_tokens(Card(16000), 1),
        ],
    )],
    ..CardRules::EMPTY
};
