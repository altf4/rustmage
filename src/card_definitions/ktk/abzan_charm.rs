pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Exile target creature with power 3 or greater.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::PowerAtLeast(3),
            }),
            program: &[Instruction::EXILE],
        },
        SpellMode::untargeted(
            "You draw two cards and you lose 2 life.",
            &[Instruction::draw(2), Instruction::lose_life(2)],
        ),
        SpellMode {
            text: "Distribute two +1/+1 counters among one or two target creatures.",
            targets: TargetPlan::between(1, 2, TargetRule::CREATURE),
            program: &[Instruction::DistributeCounters {
                total: AmountValue::Fixed(2),
                kind: CounterKind::PlusOne,
            }],
        },
    ]),
    ..CardRules::EMPTY
};
