// Complete typed Oracle behavior; see paired source provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Put two +1/+1 counters on target creature.",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::PlusOne,
                2,
            )],
        },
        SpellMode {
            text: "Exile target creature with power 2 or less.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::PowerAtMost(2),
            }),
            program: &[Instruction::Exile],
        },
        SpellMode {
            text: "Each opponent loses 3 life and you gain 3 life.",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(3)),
                Instruction::gain_life(3),
            ],
        },
    ]),
    ..CardRules::EMPTY
};
