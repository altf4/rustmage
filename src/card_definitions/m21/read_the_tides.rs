pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Draw three",
            targets: TargetPlan::NONE,
            program: &[Instruction::Draw(PlayerSet::Controller, 3)],
        },
        SpellMode {
            text: "Return creatures",
            targets: TargetPlan::Single(TargetSpec {
                rule: TargetRule::Creature,
                min: 0,
                max: 2,
            }),
            program: &[Instruction::ReturnToHand],
        },
    ]),
    ..CardRules::EMPTY
};
