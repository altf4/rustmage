const TAPPED_CREATURE: TargetRule = TargetRule::Object(ObjectTarget {
    kinds: CREATURE_KIND,
    tapped: true,
    ..ObjectTarget::ANY
});

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TAPPED_CREATURE), &[Instruction::DESTROY]),
    extras: &CardExtras {
        awaken: Some(&AwakenSpec {
            mana: ManaCost::with_symbols(5, &[ChoiceColor::White]),
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TAPPED_CREATURE),
                AwakenSpec::LAND_TARGET,
            ]),
            program: &[
                Instruction::DESTROY,
                Instruction::SelectGroup(1),
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 3),
                Instruction::animate(Subject::Targets, &AwakenSpec::LAND_FORM),
            ],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
