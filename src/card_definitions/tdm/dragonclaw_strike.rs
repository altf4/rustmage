// Directly authored from the complete pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::YOUR_CREATURE),
            TargetSpec::up_to(1, TargetRule::OPPOSING_CREATURE),
        ]),
        &[
            Instruction::SelectGroup(0),
            Instruction::double_stats(Subject::Targets),
            Instruction::Fight {
                source: 0,
                recipient: 1,
            },
        ],
    ),
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(4, &[ChoiceColor::Red]),
            ManaCost::with_symbols(4, &[ChoiceColor::Blue]),
            ManaCost::with_symbols(2, &[ChoiceColor::Blue, ChoiceColor::Red]),
            ManaCost::with_symbols(4, &[ChoiceColor::Green]),
            ManaCost::with_symbols(2, &[ChoiceColor::Red, ChoiceColor::Green]),
            ManaCost::with_symbols(2, &[ChoiceColor::Blue, ChoiceColor::Green]),
            ManaCost::with_symbols(
                0,
                &[ChoiceColor::Blue, ChoiceColor::Red, ChoiceColor::Green],
            ),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
