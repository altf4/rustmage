const BASE: Instruction = Instruction::PutTargetsInLibrary(LibraryPosition::TOP);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::CREATURE), &[BASE]),
    extras: &CardExtras {
        awaken: Some(&AwakenSpec {
            mana: ManaCost::with_symbols(4, &[ChoiceColor::White, ChoiceColor::Blue]),
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::CREATURE),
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
