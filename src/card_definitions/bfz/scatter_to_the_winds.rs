const SPELL: TargetRule = TargetRule::spell(0);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(SPELL), &[Instruction::Counter]),
    extras: &CardExtras {
        awaken: Some(&AwakenSpec {
            mana: ManaCost::with_symbols(4, &[ChoiceColor::Blue; 2]),
            targets: TargetPlan::Groups(&[TargetSpec::one(SPELL), AwakenSpec::LAND_TARGET]),
            program: &[
                Instruction::Counter,
                Instruction::SelectGroup(1),
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 3),
                Instruction::animate(Subject::Targets, &AwakenSpec::LAND_FORM),
            ],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
