pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Recover four life",
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 4)],
        },
        SpellMode {
            text: "Remove an enchantment",
            targets: one(object(32)),
            program: &[Instruction::Destroy],
        },
        SpellMode {
            text: "Give a creature a +1/+1 counter",
            targets: one(TargetRule::Creature),
            program: &[Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
                amount: 1,
            }],
        },
    ]),
    ..CardRules::EMPTY
};
