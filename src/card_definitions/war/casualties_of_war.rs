// Direct typed behavior from the pinned Oracle and XMage sources.
const ARTIFACT: TargetSpec = TargetSpec::one(TargetRule::ARTIFACT);
const CREATURE: TargetSpec = TargetSpec::one(TargetRule::CREATURE);
const ENCHANTMENT: TargetSpec = TargetSpec::one(TargetRule::ENCHANTMENT);
const LAND: TargetSpec = TargetSpec::one(TargetRule::LAND);
const WALKER: TargetSpec = TargetSpec::one(TargetRule::PLANESWALKER);
// Each combination runs its selected destruction instructions in printed order.
const fn modes(label: &'static str, targets: &'static [TargetSpec]) -> SpellMode {
    const PROGRAMS: [&[Instruction]; 5] = [
        &[Instruction::DESTROY],
        &[
            Instruction::DESTROY,
            Instruction::SelectGroup(1),
            Instruction::DESTROY,
        ],
        &[
            Instruction::DESTROY,
            Instruction::SelectGroup(1),
            Instruction::DESTROY,
            Instruction::SelectGroup(2),
            Instruction::DESTROY,
        ],
        &[
            Instruction::DESTROY,
            Instruction::SelectGroup(1),
            Instruction::DESTROY,
            Instruction::SelectGroup(2),
            Instruction::DESTROY,
            Instruction::SelectGroup(3),
            Instruction::DESTROY,
        ],
        &[
            Instruction::DESTROY,
            Instruction::SelectGroup(1),
            Instruction::DESTROY,
            Instruction::SelectGroup(2),
            Instruction::DESTROY,
            Instruction::SelectGroup(3),
            Instruction::DESTROY,
            Instruction::SelectGroup(4),
            Instruction::DESTROY,
        ],
    ];
    SpellMode {
        text: label,
        targets: TargetPlan::Groups(targets),
        program: PROGRAMS[targets.len() - 1],
    }
}
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        modes("Destroy artifact", &[ARTIFACT]),
        modes("Destroy creature", &[CREATURE]),
        modes("Destroy enchantment", &[ENCHANTMENT]),
        modes("Destroy land", &[LAND]),
        modes("Destroy planeswalker", &[WALKER]),
        modes("Destroy artifact, creature", &[ARTIFACT, CREATURE]),
        modes("Destroy artifact, enchantment", &[ARTIFACT, ENCHANTMENT]),
        modes("Destroy artifact, land", &[ARTIFACT, LAND]),
        modes("Destroy artifact, planeswalker", &[ARTIFACT, WALKER]),
        modes("Destroy creature, enchantment", &[CREATURE, ENCHANTMENT]),
        modes("Destroy creature, land", &[CREATURE, LAND]),
        modes("Destroy creature, planeswalker", &[CREATURE, WALKER]),
        modes("Destroy enchantment, land", &[ENCHANTMENT, LAND]),
        modes("Destroy enchantment, planeswalker", &[ENCHANTMENT, WALKER]),
        modes("Destroy land, planeswalker", &[LAND, WALKER]),
        modes(
            "Destroy artifact, creature, enchantment",
            &[ARTIFACT, CREATURE, ENCHANTMENT],
        ),
        modes(
            "Destroy artifact, creature, land",
            &[ARTIFACT, CREATURE, LAND],
        ),
        modes(
            "Destroy artifact, creature, planeswalker",
            &[ARTIFACT, CREATURE, WALKER],
        ),
        modes(
            "Destroy artifact, enchantment, land",
            &[ARTIFACT, ENCHANTMENT, LAND],
        ),
        modes(
            "Destroy artifact, enchantment, planeswalker",
            &[ARTIFACT, ENCHANTMENT, WALKER],
        ),
        modes(
            "Destroy artifact, land, planeswalker",
            &[ARTIFACT, LAND, WALKER],
        ),
        modes(
            "Destroy creature, enchantment, land",
            &[CREATURE, ENCHANTMENT, LAND],
        ),
        modes(
            "Destroy creature, enchantment, planeswalker",
            &[CREATURE, ENCHANTMENT, WALKER],
        ),
        modes(
            "Destroy creature, land, planeswalker",
            &[CREATURE, LAND, WALKER],
        ),
        modes(
            "Destroy enchantment, land, planeswalker",
            &[ENCHANTMENT, LAND, WALKER],
        ),
        modes(
            "Destroy artifact, creature, enchantment, land",
            &[ARTIFACT, CREATURE, ENCHANTMENT, LAND],
        ),
        modes(
            "Destroy artifact, creature, enchantment, planeswalker",
            &[ARTIFACT, CREATURE, ENCHANTMENT, WALKER],
        ),
        modes(
            "Destroy artifact, creature, land, planeswalker",
            &[ARTIFACT, CREATURE, LAND, WALKER],
        ),
        modes(
            "Destroy artifact, enchantment, land, planeswalker",
            &[ARTIFACT, ENCHANTMENT, LAND, WALKER],
        ),
        modes(
            "Destroy creature, enchantment, land, planeswalker",
            &[CREATURE, ENCHANTMENT, LAND, WALKER],
        ),
        modes(
            "Destroy artifact, creature, enchantment, land, planeswalker",
            &[ARTIFACT, CREATURE, ENCHANTMENT, LAND, WALKER],
        ),
    ]),
    mode_counts: Some(&[
        1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 4, 4, 4, 4, 4, 5,
    ]),
    ..CardRules::EMPTY
};
