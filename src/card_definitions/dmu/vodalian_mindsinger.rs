pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        independent_kicker_costs: Some([
            ManaCost {
                colored: [0, 0, 0, 1, 0, 0],
                generic: 1,
            },
            ManaCost {
                colored: [0, 0, 0, 0, 1, 0],
                generic: 1,
            },
        ]),
        kicked_entry_counters: 2,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
            base: &TargetRule::Creature,
            predicate: &TargetPredicate::PowerLessThanSourcePower,
        })),
        program: &[Instruction::GainControlTargetsWhileSourceControlled],
    }],
    ..CardRules::EMPTY
};
