pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::draw(2)]),
    extras: &CardExtras {
        awaken: Some(&AwakenSpec {
            mana: ManaCost::with_symbols(5, &[ChoiceColor::Blue]),
            targets: TargetPlan::Single(AwakenSpec::LAND_TARGET),
            program: &[
                Instruction::draw(2),
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 4),
                Instruction::animate(Subject::Targets, &AwakenSpec::LAND_FORM),
            ],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
