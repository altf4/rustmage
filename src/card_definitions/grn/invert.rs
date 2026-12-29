pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(2, TargetRule::CREATURE),
        &[Instruction::SwitchPowerToughnessUntilEndOfTurn(
            Subject::Targets,
        )],
    ),
    extras: &CardExtras {
        split_parent: Some(Card(11532)),
        cost_alternatives: &[
            ManaCost::with_symbols(0, &[ChoiceColor::Blue]),
            ManaCost::with_symbols(0, &[ChoiceColor::Red]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
