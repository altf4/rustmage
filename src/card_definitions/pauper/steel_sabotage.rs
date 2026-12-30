pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Counter target artifact spell.",
            targets: one(TargetRule::spell(ARTIFACT_KIND)),
            program: &[Instruction::Counter],
        },
        SpellMode {
            text: "Return target artifact to its owner's hand.",
            targets: one(TargetRule::ARTIFACT),
            program: &[Instruction::RETURN_TO_HAND],
        },
    ]),
    ..CardRules::EMPTY
};
