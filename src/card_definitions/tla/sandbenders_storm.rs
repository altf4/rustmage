// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Destroy target creature with power 4 or greater.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::PowerAtLeast(4),
            }),
            program: &[Instruction::DESTROY],
        },
        SpellMode {
            text: "Earthbend 3.",
            targets: one(TargetRule::your_permanent(LAND_KIND)),
            program: &[
                Instruction::AnimateEarthbendTargets,
                Instruction::RegisterEarthbendReturn,
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 3),
            ],
        },
    ]),
    ..CardRules::EMPTY
};
