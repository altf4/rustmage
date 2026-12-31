const TAP: Instruction = Instruction::Tap(Subject::Targets);
const LOCK: Instruction = Instruction::PreventNextControllerUntap(Subject::Targets);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::CREATURE), &[TAP, LOCK]),
    extras: &CardExtras {
        awaken: Some(&AwakenSpec {
            mana: ManaCost::with_symbols(4, &[ChoiceColor::Blue]),
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::CREATURE),
                AwakenSpec::LAND_TARGET,
            ]),
            program: &[
                TAP,
                LOCK,
                Instruction::SelectGroup(1),
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 3),
                Instruction::animate(Subject::Targets, &AwakenSpec::LAND_FORM),
            ],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
