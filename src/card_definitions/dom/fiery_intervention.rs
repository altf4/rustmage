pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Deal 5 damage to target creature",
            targets: one(TargetRule::Creature),
            program: &[Instruction::Damage(5)],
        },
        SpellMode {
            text: "Destroy target artifact",
            targets: one(object(16)),
            program: &[Instruction::Destroy],
        },
    ]),
    ..CardRules::EMPTY
};
