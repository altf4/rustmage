pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Destroy an artifact",
            targets: one(TargetRule::ARTIFACT),
            program: &[Instruction::DESTROY],
        },
        SpellMode::untargeted(
            "Stop ground creatures from blocking",
            &[Instruction::ProhibitNonflyingBlocksThisTurn],
        ),
    ]),
    ..CardRules::EMPTY
};
