// Pinned Oracle and complete XMage class: each mode has its own target plan.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Interfere",
            targets: one(TargetRule::SPELL),
            program: &[Instruction::counter_unless_pay::<3>(
                CounterSubject::Targets,
            )],
        },
        SpellMode {
            text: "Observe",
            targets: TargetPlan::up_to(1, TargetRule::CREATURE),
            program: &[
                Instruction::Tap(Subject::Targets),
                Instruction::put_counters(Subject::Targets, CounterKind::Stun, 1),
                Instruction::draw(1),
            ],
        },
    ]),
    ..CardRules::EMPTY
};
