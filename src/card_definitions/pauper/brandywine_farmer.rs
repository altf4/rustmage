pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::create_tokens(Card(5246), 1)]),
        TriggeredAbility::untargeted(
            TriggerCondition::SelfLeaves,
            &[Instruction::create_tokens(Card(5246), 1)],
        ),
    ],
    ..CardRules::EMPTY
};
