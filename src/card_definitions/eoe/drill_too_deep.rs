// Direct typed behavior from the pinned Oracle and XMage sources.
const CONTROLLED: TargetRule = TargetRule::your_permanent(0);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Put five charge counters on target Spacecraft or Planet you control.",
            targets: one(TargetRule::Union(&[
                TargetRule::Filtered {
                    base: &CONTROLLED,
                    predicate: &TargetPredicate::Subtype("Spacecraft"),
                },
                TargetRule::Filtered {
                    base: &CONTROLLED,
                    predicate: &TargetPredicate::Subtype("Planet"),
                },
            ])),
            program: &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::Charge,
                5,
            )],
        },
        SpellMode {
            text: "Destroy target artifact.",
            targets: one(TargetRule::ARTIFACT),
            program: &[Instruction::DESTROY],
        },
    ]),
    ..CardRules::EMPTY
};
