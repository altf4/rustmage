// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(8, 8),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(
            1,
            TargetRule::Object(ObjectTarget {
                nonland: true,
                ..ObjectTarget::OPPONENTS
            }),
        ),
        program: &[
            Instruction::Tap(Subject::Targets),
            Instruction::RememberCount(AmountValue::NonbasicLandsYouControl),
            Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::Stun,
                amount: AmountValue::RememberedCount,
            },
            Instruction::GainLife(PlayerSet::Controller, AmountValue::RememberedCount),
        ],
    }],
    ..CardRules::EMPTY
};
