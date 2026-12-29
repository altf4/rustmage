pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Counter target artifact spell.",
            targets: one(TargetRule::spell(16)),
            program: &[Instruction::Counter],
        },
        SpellMode {
            text: "Return target artifact to its owner's hand.",
            targets: one(object(16)),
            program: &[Instruction::RETURN_TO_HAND],
        },
    ]),
    ..CardRules::EMPTY
};
