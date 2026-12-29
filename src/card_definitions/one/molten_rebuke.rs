const DAMAGE: TargetRule = TargetRule::CREATURE_OR_PLANESWALKER;
const EQUIPMENT: TargetRule = TargetRule::Filtered {
    base: &TargetRule::PERMANENT,
    predicate: &TargetPredicate::Subtype("Equipment"),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Molten Rebuke deals 5 damage to target creature or planeswalker.",
            targets: one(DAMAGE),
            program: &[Instruction::damage(5)],
        },
        SpellMode {
            text: "Destroy target Equipment.",
            targets: one(EQUIPMENT),
            program: &[Instruction::DESTROY],
        },
        SpellMode {
            text: "Deal 5 damage to target creature or planeswalker and destroy target Equipment.",
            targets: TargetPlan::Groups(&[TargetSpec::one(DAMAGE), TargetSpec::one(EQUIPMENT)]),
            program: &[
                Instruction::damage(5),
                Instruction::SelectGroup(1),
                Instruction::DESTROY,
            ],
        },
    ]),
    ..CardRules::EMPTY
};
