const SWEEP: Instruction = Instruction::affect_group(
    BattlefieldGroup::Matching(&[BattlefieldFilter {
        nonland: true,
        ..BattlefieldFilter::CREATURE
    }]),
    BattlefieldGroupEffect::Destroy,
);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[SWEEP]),
    extras: &CardExtras {
        awaken: Some(&AwakenSpec {
            mana: ManaCost::with_symbols(5, &[ChoiceColor::White; 3]),
            targets: TargetPlan::Single(AwakenSpec::LAND_TARGET),
            program: &[
                SWEEP,
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 4),
                Instruction::animate(Subject::Targets, &AwakenSpec::LAND_FORM),
            ],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
