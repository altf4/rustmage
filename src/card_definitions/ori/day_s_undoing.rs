pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ShuffleHandAndGraveyardThenDraw {
                players: PlayerSet::Each,
                amount: 7,
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::ControllerTurn),
                minimum: 1,
                skip: 1,
            },
            Instruction::EndTurn,
        ],
    ),
    ..CardRules::EMPTY
};
