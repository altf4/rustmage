pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacksAlone,
        targets: TargetPlan::NONE,
        program: &[Instruction::DoublePowerAndToughness(Subject::Source)],
    }],
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            generic: 3,
            ..ManaCost::ZERO
        }),
        kicked_entry_counters: 5,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
