// Direct typed behavior from the pinned Oracle and XMage sources.
const SHRINK: Instruction = Instruction::grow(Subject::Targets, -1, -1);
const COUNTER: Instruction = Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Target creature gets -1/-1 until end of turn.",
            targets: one(TargetRule::CREATURE),
            program: &[SHRINK],
        },
        SpellMode {
            text: "Put a +1/+1 counter on target creature.",
            targets: one(TargetRule::CREATURE),
            program: &[COUNTER],
        },
        SpellMode {
            text: "Both modes",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::CREATURE),
                TargetSpec::one(TargetRule::CREATURE),
            ]),
            program: &[SHRINK, Instruction::SelectGroup(1), COUNTER],
        },
    ]),
    mode_counts: Some(&[1, 1, 2]),
    ..CardRules::EMPTY
};
