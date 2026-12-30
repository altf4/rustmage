// Complete printed behavior; mode combinations resolve in printed order.
// Base mana, identity and format metadata come from the pinned card facts.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Counter and evasion",
            targets: one(TargetRule::CREATURE),
            program: &[
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
                Instruction::cannot_be_blocked(Subject::Targets),
            ],
        },
        SpellMode {
            text: "Owner chooses library end",
            targets: one(TargetRule::ARTIFACT_OR_CREATURE),
            program: &[Instruction::OwnerLibrary(OwnerLibraryChoice::TopOrBottom)],
        },
        SpellMode {
            text: "Counter and evasion + Owner chooses library end",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::CREATURE),
                TargetSpec::one(TargetRule::ARTIFACT_OR_CREATURE),
            ]),
            program: &[
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
                Instruction::cannot_be_blocked(Subject::Targets),
                Instruction::SelectGroup(1),
                Instruction::OwnerLibrary(OwnerLibraryChoice::TopOrBottom),
            ],
        },
    ]),
    mode_counts: Some(&[1, 1, 2]),
    mode_costs: Some(&[generic(3), generic(2), generic(5)]),
    ..CardRules::EMPTY
};
