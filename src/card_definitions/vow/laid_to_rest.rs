pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::on_departure(
            DepartureRule {
                subtypes: &["Human"],
                ..DepartureRule::YOUR_PERMANENT_DIES
            },
            &[Instruction::draw(1)],
        ),
        TriggeredAbility::on_departure(
            DepartureRule {
                counters: DepartureCounters::Kind(CounterKind::PlusOne),
                ..DepartureRule::YOUR_CREATURE_DIES
            },
            &[Instruction::gain_life(2)],
        ),
    ],
    ..CardRules::EMPTY
};
