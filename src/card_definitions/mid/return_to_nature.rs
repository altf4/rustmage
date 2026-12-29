pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Destroy an artifact",
            targets: one(object(16)),
            program: &[Instruction::Destroy],
        },
        SpellMode {
            text: "Destroy an enchantment",
            targets: one(object(32)),
            program: &[Instruction::Destroy],
        },
        SpellMode {
            text: "Exile a graveyard card",
            targets: one(TargetRule::graveyard(0, TargetRelation::Any)),
            program: &[Instruction::Exile],
        },
    ]),
    ..CardRules::EMPTY
};
