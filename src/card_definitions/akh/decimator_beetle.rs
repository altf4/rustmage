// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::MinusOne,
                1,
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacksDefendingPlayer,
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::YOUR_CREATURE),
                TargetSpec::up_to(1, TargetRule::DEFENDING_CREATURE),
            ]),
            program: &[
                Instruction::RemoveCountersOfKind {
                    subject: Subject::Targets,
                    kind: CounterKind::MinusOne,
                    amount: AmountValue::Fixed(1),
                },
                Instruction::SelectGroup(1),
                Instruction::put_counters(Subject::Targets, CounterKind::MinusOne, 1),
            ],
        },
    ],
    ..CardRules::EMPTY
};
