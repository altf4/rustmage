// Direct typed behavior from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Player {
                opponent_only: true,
            }),
            TargetSpec {
                rule: TargetRule::Creature,
                min: 0,
                max: 1,
            },
        ]),
        &[
            Instruction::RevealHandDiscard { excluded_kinds: 2 },
            Instruction::SelectGroup(1),
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 2),
        ],
    ),
    ..CardRules::EMPTY
};
