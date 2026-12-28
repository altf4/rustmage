pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PermanentLeaves(DepartureFilter {
            kinds: 16,
            relation: CastRelation::Any,
            other: false,
            graveyard_only: true,
            counters: DepartureCounters::Unrestricted,
        }),
        targets: TargetPlan::NONE,
        program: &[
            Instruction::May { skip: 1 },
            Instruction::GainLife(PlayerSet::Controller, 5),
        ],
    }],
    ..CardRules::EMPTY
};
