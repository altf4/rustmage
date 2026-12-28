// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::creature_you_control()),
            program: &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::MinusOne,
                2,
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfCountersAdded {
                kind: CounterKind::MinusOne,
                controller_only: true,
            },
            targets: one(TargetRule::Filtered {
                base: &TargetRule::creature_you_control(),
                predicate: &TargetPredicate::OtherThanSource,
            }),
            program: &[Instruction::RemoveCountersOfKind {
                subject: Subject::Targets,
                kind: CounterKind::MinusOne,
                amount: AmountValue::Fixed(1),
            }],
        },
    ],
    ..CardRules::EMPTY
};
