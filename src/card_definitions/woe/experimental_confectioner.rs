pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::create_tokens(Card(5246), 1)]),
        TriggeredAbility::untargeted(
            TriggerCondition::Sacrificed {
                filter: SacrificeFilter::FOOD,
                own_turn: false,
            },
            &[Instruction::create_tokens(Card(5323), 1)],
        ),
    ],
    ..CardRules::EMPTY
};
