pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Counter target spell unless its controller pays {4}.",
            targets: one(TargetRule::SPELL),
            program: &[Instruction::counter_unless_pay::<4>(
                CounterSubject::Targets,
            )],
        },
        SpellMode::untargeted(
            "Draw two cards, then discard a card.",
            &[Instruction::draw(2), Instruction::discard(1)],
        ),
    ]),
    ..CardRules::EMPTY
};
