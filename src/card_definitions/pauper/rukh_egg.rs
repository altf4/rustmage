pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    triggers: &[
        TriggeredAbility::dies(&[Instruction::schedule_next(TriggerStep::End, 1)]),
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::create_tokens(Card(15999), 1)],
        ),
    ],
    ..CardRules::EMPTY
};
