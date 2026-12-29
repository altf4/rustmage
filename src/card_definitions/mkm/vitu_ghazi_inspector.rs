pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEvidence,
        targets: one(TargetRule::CREATURE),
        program: &[
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
            Instruction::gain_life(2),
        ],
    }],
    keywords: Keywords::REACH,
    extras: &CardExtras {
        collect_evidence: Some((6, 0)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
