pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Target creature gets +2/+2 until end of turn.",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::grow(Subject::Targets, 2, 2)],
        },
        SpellMode {
            text: "Target creature gets -1/-1 until end of turn.",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::grow(Subject::Targets, -1, -1)],
        },
        SpellMode {
            text: "You gain 2 life.",
            targets: TargetPlan::NONE,
            program: &[Instruction::gain_life(2)],
        },
    ]),
    ..CardRules::EMPTY
};
