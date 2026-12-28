pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::FLYING.union(Keywords::TRAMPLE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::LifeLostExactly {
            relation: CastRelation::Opponent,
            amount: 1,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
            Instruction::ExileTopPlayUntilNextEndStep(1),
        ],
    }],
    ..CardRules::EMPTY
};
