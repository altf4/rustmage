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
            ManaCost {
                colored: [0, 1, 0, 0, 0, 0],
                generic: 0,
            },
            ManaCost {
                colored: [0, 0, 0, 1, 0, 0],
                generic: 0,
            },
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
