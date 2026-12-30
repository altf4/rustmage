// Complete typed behavior from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::If {
                guard: StepGuard::at_most(StatValue::ControllerHandSize, 0),
                skip: 1,
            },
            Instruction::surveil(3),
            Instruction::draw(3),
        ],
    ),
    extras: &CardExtras {
        plot_cost: Some(ManaCost::with_symbols(3, &[ChoiceColor::Blue])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
