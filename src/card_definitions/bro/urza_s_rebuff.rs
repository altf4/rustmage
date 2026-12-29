pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Counter a spell",
            targets: one(TargetRule::SPELL),
            program: &[Instruction::Counter],
        },
        SpellMode {
            text: "Tap creatures",
            targets: TargetPlan::up_to(2, TargetRule::CREATURE),
            program: &[Instruction::Tap(Subject::Targets)],
        },
    ]),

    ..CardRules::EMPTY
};
