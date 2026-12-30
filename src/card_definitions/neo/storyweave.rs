pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Put two +1/+1 counters on target creature you control.",
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::PlusOne,
                2,
            )],
        },
        SpellMode {
            text: "Put two lore counters on target Saga you control.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::your_permanent(0),
                predicate: &TargetPredicate::Subtype("Saga"),
            }),
            program: &[
                Instruction::put_counters(Subject::Targets, CounterKind::Lore, 2),
                Instruction::NextEnchantmentCreatureEntryCounters(2),
            ],
        },
    ]),
    ..CardRules::EMPTY
};
