// Source-audited direct typed definition; see paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::up_to(
            2,
            TargetRule::Filtered {
                base: &TargetRule::in_your_graveyard(1),
                predicate: &TargetPredicate::PowerAtMost(2),
            },
        ),
        program: &[Instruction::ReturnToBattlefieldThenCounters(&[(
            CounterKind::PlusOne,
            1,
        )])],
    }],
    ..CardRules::EMPTY
};
