pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::BattlefieldDeparture(DepartureRule {
                subtypes: &["Human"],
                relation: CastRelation::You,
                ..DepartureRule::DIES
            }),
            &[Instruction::draw(1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::BattlefieldDeparture(DepartureRule {
                counters: DepartureCounters::Kind(CounterKind::PlusOne),
                ..DepartureRule::YOUR_CREATURE_DIES
            }),
            &[Instruction::gain_life(2)],
        ),
    ],
    ..CardRules::EMPTY
};
