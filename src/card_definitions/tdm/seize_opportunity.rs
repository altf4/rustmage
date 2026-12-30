pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode::untargeted(
            "Exile the top two cards of your library. Until the end of your next turn, you may play those cards.",
            &[Instruction::exile_and_play_through_next_turn(2)],
        ),
        SpellMode {
            text: "Up to two target creatures each get +2/+1 until end of turn.",
            targets: TargetPlan::up_to(2, TargetRule::CREATURE),
            program: &[Instruction::grow(Subject::Targets, 2, 1)],
        },
    ]),
    ..CardRules::EMPTY
};
