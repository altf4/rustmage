const INCUBATOR: TargetRule = TargetRule::Filtered {
    base: &TargetRule::Filtered {
        base: &TargetRule::your_permanent(0),
        predicate: &TargetPredicate::Subtype("Incubator"),
    },
    predicate: &TargetPredicate::Token,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "Add a +1/+1 counter",
                targets: one(TargetRule::your_permanent(1 | 16)),
                program: &[Instruction::put_counters(
                    Subject::Targets,
                    CounterKind::PlusOne,
                    1,
                )],
            },
            SpellMode {
                text: "Transform an Incubator",
                targets: one(INCUBATOR),
                program: &[Instruction::TransformTarget],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
