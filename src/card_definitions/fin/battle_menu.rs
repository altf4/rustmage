pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode::untargeted(
            "Attack — Create a 2/2 white Knight creature token.",
            &[Instruction::create_tokens(Card(5236), 1)],
        ),
        SpellMode {
            text: "Ability — Target creature gets +0/+4 until end of turn.",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::grow(Subject::Targets, 0, 4)],
        },
        SpellMode {
            text: "Magic — Destroy target creature with power 4 or greater.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::PowerAtLeast(4),
            }),
            program: &[Instruction::DESTROY],
        },
        SpellMode::untargeted("Item — You gain 4 life.", &[Instruction::gain_life(4)]),
    ]),
    ..CardRules::EMPTY
};
