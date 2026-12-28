// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::creature_you_control()),
            program: &[Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::MinusOne,
                amount: 1,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacksDefendingPlayer,
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::creature_you_control()),
                TargetSpec {
                    rule: TargetRule::DefendingCreature,
                    min: 0,
                    max: 1,
                },
            ]),
            program: &[
                Instruction::RemoveCounter {
                    subject: Subject::Targets,
                    kind: CounterKind::MinusOne,
                },
                Instruction::SelectGroup(1),
                Instruction::PutCounters {
                    subject: Subject::Targets,
                    kind: CounterKind::MinusOne,
                    amount: 1,
                },
            ],
        },
    ],
    ..CardRules::EMPTY
};
