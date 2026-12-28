pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Cast into the Fire deals 1 damage to each of up to two target creatures.",
            targets: TargetPlan::Single(TargetSpec {
                rule: TargetRule::Creature,
                min: 0,
                max: 2,
            }),
            program: &[Instruction::Damage(1)],
        },
        SpellMode {
            text: "Exile target artifact.",
            targets: one(object(16)),
            program: &[Instruction::Exile],
        },
    ]),
    ..CardRules::EMPTY
};
