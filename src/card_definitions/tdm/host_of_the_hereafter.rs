// Source-audited direct typed definition; see the paired provenance record.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::PlusOne, 2)],
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            counters: DepartureCounters::Any,
            ..DepartureRule::SELF_OR_YOUR_CREATURE_DIES
        }),
        targets: TargetPlan::up_to(1, TargetRule::YOUR_CREATURE),
        program: &[Instruction::PutSavedCounters {
            from: TriggerObject::Event,
            subject: Subject::Targets,
        }],
    }],
    ..CardRules::EMPTY
};
