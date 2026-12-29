pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::create_tokens(Card(5241), 1)]),
        TriggeredAbility::untargeted(
            TriggerCondition::BattlefieldDeparture(DepartureRule::YOUR_CREATURE_DIES),
            &[
                Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(1)),
                Instruction::gain_life(1),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
