// Typed rules from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Creatures you control get +2/+0",
            targets: TargetPlan::NONE,
            program: &[Instruction::grow_group(
                BattlefieldGroup::YOUR_CREATURES,
                2,
                0,
            )],
        },
        SpellMode {
            text: "Creatures you control get +0/+2",
            targets: TargetPlan::NONE,
            program: &[Instruction::grow_group(
                BattlefieldGroup::YOUR_CREATURES,
                0,
                2,
            )],
        },
        SpellMode {
            text: "Both modes",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::grow_group(BattlefieldGroup::YOUR_CREATURES, 2, 0),
                Instruction::grow_group(BattlefieldGroup::YOUR_CREATURES, 0, 2),
            ],
        },
    ]),
    mode_counts: Some(&[1, 1, 2]),
    mode_costs: Some(&[
        ManaCost::ZERO,
        ManaCost::ZERO,
        ManaCost::with_symbols(1, &[ChoiceColor::White]),
    ]),
    ..CardRules::EMPTY
};
