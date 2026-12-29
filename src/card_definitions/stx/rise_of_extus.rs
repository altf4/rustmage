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
            ManaCost::with_symbols(4, &[ChoiceColor::White, ChoiceColor::Black]),
            ManaCost::with_symbols(4, &[ChoiceColor::White; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
