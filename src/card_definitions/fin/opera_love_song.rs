// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode::untargeted(
            "Exile two cards you may play until your next end step.",
            &[Instruction::exile_for_play(
                AmountValue::Fixed(2),
                ExileWindow::UntilNextEndStep,
            )],
        ),
        SpellMode {
            text: "One or two target creatures each get +2/+0 until end of turn.",
            targets: TargetPlan::between(1, 2, TargetRule::CREATURE),
            program: &[Instruction::grow(Subject::Targets, 2, 0)],
        },
    ]),
    ..CardRules::EMPTY
};
