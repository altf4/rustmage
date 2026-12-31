pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::WithoutSubtype("Zombie"),
            }),
            TargetSpec::up_to(
                1,
                TargetRule::Filtered {
                    base: &TargetRule::graveyard(0, TargetRelation::You),
                    predicate: &TargetPredicate::Subtype("Zombie"),
                },
            ),
        ]),
        &[
            Instruction::MoveTargets {
                movement: TargetMove::Destroy { regenerate: false },
                all_groups: false,
            },
            Instruction::SelectGroup(1),
            Instruction::RETURN_TO_HAND,
        ],
    ),
    ..CardRules::EMPTY
};
