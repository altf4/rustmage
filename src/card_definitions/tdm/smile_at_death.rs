// Source-audited direct typed definition; see paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_UPKEEP,
        targets: TargetPlan::up_to(
            2,
            TargetRule::Filtered {
                base: &TargetRule::in_your_graveyard(CREATURE_KIND),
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
