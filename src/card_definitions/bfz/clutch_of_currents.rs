pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::CREATURE), &[Instruction::RETURN_TO_HAND]),
    extras: &CardExtras {
        awaken: Some(&AwakenSpec {
            mana: ManaCost::with_symbols(4, &[ChoiceColor::Blue]),
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::CREATURE),
                AwakenSpec::LAND_TARGET,
            ]),
            program: &[
                Instruction::RETURN_TO_HAND,
                Instruction::SelectGroup(1),
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 3),
                Instruction::animate(Subject::Targets, &AwakenSpec::LAND_FORM),
            ],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
