pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Deal 5 damage to target creature",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::damage(5)],
        },
        SpellMode {
            text: "Destroy target artifact",
            targets: one(TargetRule::ARTIFACT),
            program: &[Instruction::DESTROY],
        },
    ]),
    ..CardRules::EMPTY
};
