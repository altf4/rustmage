pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Intimidate Them",
            targets: TargetPlan::up_to(2, TargetRule::CREATURE),
            program: &[Instruction::prevent_blocking(Subject::Targets)],
        },
        SpellMode {
            text: "Fend Them Off",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::grow(Subject::Targets, 3, 1)],
        },
    ]),

    ..CardRules::EMPTY
};
