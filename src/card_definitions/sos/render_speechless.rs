// Direct typed behavior from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::OPPONENT),
            TargetSpec::up_to(1, TargetRule::CREATURE),
        ]),
        &[
            Instruction::RevealHandDiscard {
                excluded_kinds: LAND_KIND,
            },
            Instruction::SelectGroup(1),
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 2),
        ],
    ),
    ..CardRules::EMPTY
};
