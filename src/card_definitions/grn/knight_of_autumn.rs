// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "Put two +1/+1 counters on this creature.",
                targets: TargetPlan::NONE,
                program: &[Instruction::PutCounters {
                    subject: Subject::Source,
                    kind: CounterKind::PlusOne,
                    amount: 2,
                }],
            },
            SpellMode {
                text: "Destroy target artifact or enchantment.",
                targets: one(object(16 | 32)),
                program: &[Instruction::Destroy],
            },
            SpellMode {
                text: "You gain 4 life.",
                targets: TargetPlan::NONE,
                program: &[Instruction::GainLife(PlayerSet::Controller, 4)],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
