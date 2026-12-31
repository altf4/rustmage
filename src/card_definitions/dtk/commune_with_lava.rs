pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::exile_for_play(
            AmountValue::ChosenX,
            ExileWindow::ThroughNextTurn,
        )],
    ),
    ..CardRules::EMPTY
};
