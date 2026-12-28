pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Counter target artifact spell.",
            targets: one(TargetRule::SpellKinds {
                kinds: 16,
                excluded: 0,
            }),
            program: &[Instruction::Counter],
        },
        SpellMode {
            text: "Return target artifact to its owner's hand.",
            targets: one(object(16)),
            program: &[Instruction::ReturnToHand],
        },
    ]),
    ..CardRules::EMPTY
};
