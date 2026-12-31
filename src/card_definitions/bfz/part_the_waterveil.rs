const EXTRA_TURN: Instruction = Instruction::ExtraTurn {
    power_up_prohibited: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[EXTRA_TURN, Instruction::ExileResolvingSpell],
    ),
    extras: &CardExtras {
        awaken: Some(&AwakenSpec {
            mana: ManaCost::with_symbols(6, &[ChoiceColor::Blue; 3]),
            targets: TargetPlan::Single(AwakenSpec::LAND_TARGET),
            program: &[
                EXTRA_TURN,
                Instruction::ExileResolvingSpell,
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 6),
                Instruction::animate(Subject::Targets, &AwakenSpec::LAND_FORM),
            ],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
