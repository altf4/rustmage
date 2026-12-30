pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::If {
                guard: StepGuard::at_least(StatValue::GRAVEYARD_CARDS, 7),
                skip: 2,
            },
            Instruction::AddMana(ManaProduction::colored(ChoiceColor::Black, 5)),
            Instruction::Skip(1),
            Instruction::AddMana(ManaProduction::colored(ChoiceColor::Black, 3)),
        ],
    ),
    ..CardRules::EMPTY
};
