pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::BattlefieldDeparture(DepartureRule {
            relation: CastRelation::You,
            subject: DepartureSubject::Token,
            ..DepartureRule::ANY
        }),
        &[
            Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(1)),
            Instruction::gain_life(1),
        ],
    )],
    ..CardRules::EMPTY
};
