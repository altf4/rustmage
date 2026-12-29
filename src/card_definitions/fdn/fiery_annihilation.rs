// Direct typed behavior; complete Oracle and pinned executable sources reviewed.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::CREATURE),
            TargetSpec::up_to(
                1,
                TargetRule::Grouped {
                    base: &TargetRule::Filtered {
                        base: &TargetRule::PERMANENT,
                        predicate: &TargetPredicate::Subtype("Equipment"),
                    },
                    constraint: TargetGroupConstraint::AttachedToGroup(0),
                },
            ),
        ]),
        &[
            Instruction::damage(5),
            Instruction::SelectGroup(1),
            Instruction::EXILE,
            Instruction::SelectGroup(0),
            Instruction::ExileIfDiesThisTurn,
        ],
    ),
    ..CardRules::EMPTY
};
