const BASE: Instruction = Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 2);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::PERMANENT), &[BASE]),
    extras: &CardExtras {
        awaken: Some(&AwakenSpec {
            mana: ManaCost::with_symbols(6, &[ChoiceColor::Green]),
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::PERMANENT),
                AwakenSpec::LAND_TARGET,
            ]),
            program: &[
                BASE,
                Instruction::SelectGroup(1),
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 4),
                Instruction::animate(Subject::Targets, &AwakenSpec::LAND_FORM),
            ],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
