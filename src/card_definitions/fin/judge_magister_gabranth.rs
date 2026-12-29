pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            kinds: CREATURE_KIND | ARTIFACT_KIND,
            relation: CastRelation::You,
            subject: DepartureSubject::Other,
            ..DepartureRule::DIES
        }),
        targets: TargetPlan::NONE,
        program: &[Instruction::put_counters(
            Subject::Source,
            CounterKind::PlusOne,
            1,
        )],
    }],
    ..CardRules::EMPTY
};
