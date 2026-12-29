pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::Exploit]),
        TriggeredAbility::untargeted(
            TriggerCondition::ControlledCreatureExploitsNontoken,
            &[Instruction::create_tokens(Card(5258), 1)],
        ),
    ],
    ..CardRules::EMPTY
};
