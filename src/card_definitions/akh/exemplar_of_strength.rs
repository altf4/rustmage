// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::creature_you_control()),
            program: &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::MinusOne,
                3,
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::RemoveSourceCounterIfAny {
                    kind: CounterKind::MinusOne,
                    skip: 1,
                },
                Instruction::gain_life(1),
            ],
        },
    ],
    ..CardRules::EMPTY
};
