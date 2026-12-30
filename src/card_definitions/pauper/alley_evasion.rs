pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Target creature you control gets +1/+2 until end of turn.",
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[Instruction::grow(Subject::Targets, 1, 2)],
        },
        SpellMode {
            text: "Return target creature you control to its owner's hand.",
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[Instruction::RETURN_TO_HAND],
        },
    ]),
    ..CardRules::EMPTY
};
