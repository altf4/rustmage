// Complete printed behavior; mode combinations resolve in printed order.
// Base mana, identity and format metadata come from the pinned card facts.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Deal 4 damage",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::damage(4)],
        },
        SpellMode {
            text: "Destroy artifact",
            targets: one(TargetRule::ARTIFACT),
            program: &[Instruction::DESTROY],
        },
        SpellMode {
            text: "Deal 4 damage + Destroy artifact",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::CREATURE),
                TargetSpec::one(TargetRule::ARTIFACT),
            ]),
            program: &[
                Instruction::damage(4),
                Instruction::SelectGroup(1),
                Instruction::DESTROY,
            ],
        },
    ]),
    mode_counts: Some(&[1, 1, 2]),
    mode_costs: Some(&[generic(2), generic(2), generic(4)]),
    ..CardRules::EMPTY
};
