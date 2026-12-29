pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Cast into the Fire deals 1 damage to each of up to two target creatures.",
            targets: TargetPlan::up_to(2, TargetRule::CREATURE),
            program: &[Instruction::damage(1)],
        },
        SpellMode {
            text: "Exile target artifact.",
            targets: one(TargetRule::ARTIFACT),
            program: &[Instruction::EXILE],
        },
    ]),
    ..CardRules::EMPTY
};
