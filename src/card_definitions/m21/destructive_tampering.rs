pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Destroy an artifact",
            targets: one(TargetRule::ARTIFACT),
            program: &[Instruction::DESTROY],
        },
        SpellMode {
            text: "Stop ground creatures from blocking",
            targets: TargetPlan::NONE,
            program: &[Instruction::ProhibitNonflyingBlocksThisTurn],
        },
    ]),
    ..CardRules::EMPTY
};
