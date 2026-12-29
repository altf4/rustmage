pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode::untargeted("Recover four life", &[Instruction::gain_life(4)]),
        SpellMode {
            text: "Remove an enchantment",
            targets: one(TargetRule::ENCHANTMENT),
            program: &[Instruction::DESTROY],
        },
        SpellMode {
            text: "Give a creature a +1/+1 counter",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::PlusOne,
                1,
            )],
        },
    ]),
    ..CardRules::EMPTY
};
