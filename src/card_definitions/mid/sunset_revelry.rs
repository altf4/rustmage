pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::IfResolvedStatAtLeast {
                value: ResolvedStatValue::Stat(StatValue::Not(&StatValue::ControllerHasMostLife)),
                minimum: 1,
                skip: 1,
            },
            Instruction::gain_life(4),
            Instruction::If {
                guard: StepGuard::OpponentControlsMoreCreatures,
                skip: 1,
            },
            Instruction::create_tokens(Card(5254), 2),
            Instruction::If {
                guard: StepGuard::OpponentHasMoreCardsInHand,
                skip: 1,
            },
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
