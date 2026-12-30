// Direct typed behavior from the pinned Oracle and XMage sources.
const CREATURE: TargetSpec = TargetSpec::one(TargetRule::in_your_graveyard(CREATURE_KIND));
const WALKER: TargetSpec = TargetSpec::one(TargetRule::in_your_graveyard(PLANESWALKER_KIND));
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Return a creature card",
            targets: TargetPlan::Single(CREATURE),
            program: &[Instruction::RETURN_TO_HAND],
        },
        SpellMode {
            text: "Return a planeswalker card",
            targets: TargetPlan::Single(WALKER),
            program: &[Instruction::RETURN_TO_HAND],
        },
        SpellMode {
            text: "Return a creature card and a planeswalker card",
            targets: TargetPlan::Groups(&[CREATURE, WALKER]),
            program: &[
                Instruction::RETURN_TO_HAND,
                Instruction::SelectGroup(1),
                Instruction::RETURN_TO_HAND,
            ],
        },
    ]),
    mode_counts: Some(&[1, 1, 2]),
    ..CardRules::EMPTY
};
