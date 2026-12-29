pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::CREATURE),
            TargetSpec::up_to(
                1,
                TargetRule::graveyard(INSTANT_OR_SORCERY, TargetRelation::Any),
            ),
        ]),
        &[
            Instruction::EXILE,
            Instruction::SelectGroup(1),
            Instruction::EXILE,
            Instruction::Learn,
        ],
    ),
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost {
                generic: 4,
                colored: [1, 0, 1, 0, 0, 0],
            },
            ManaCost {
                generic: 4,
                colored: [2, 0, 0, 0, 0, 0],
            },
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
