pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Foil Their Scheme",
            targets: one(TargetRule::SPELL),
            program: &[Instruction::Counter],
        },
        SpellMode::untargeted(
            "Learn Their Secrets",
            &[Instruction::draw(2), Instruction::discard(2)],
        ),
    ]),

    ..CardRules::EMPTY
};
