pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::CREATURE),
        program: &[
            Instruction::Tap(Subject::Targets),
            Instruction::IfEvidence { skip: 1 },
            Instruction::put_counters(Subject::Targets, CounterKind::Stun, 1),
        ],
    }],
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        collect_evidence: Some((6, 0)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
