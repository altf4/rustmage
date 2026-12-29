pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::mill(PlayerSet::Controller, 3),
            Instruction::RecoverMilled {
                filter: MilledFilter::SubtypeOrKindsAtMost {
                    subtype: "Plains",
                    kinds: CREATURE_KIND,
                    maximum: 3,
                },
                skip: 1,
            },
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
        ],
    }],
    ..CardRules::EMPTY
};
