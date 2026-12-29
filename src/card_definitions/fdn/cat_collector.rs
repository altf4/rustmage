pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::create_tokens(Card(5246), 1)]),
        TriggeredAbility::untargeted(
            TriggerCondition::LifeGained {
                first_only: true,
                own_turn: true,
            },
            &[Instruction::create_tokens(Card(5261), 1)],
        ),
    ],
    ..CardRules::EMPTY
};
