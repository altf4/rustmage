const GRAVE: TargetRule = TargetRule::in_your_graveyard(CREATURE_KIND);
const HUMAN: TargetSpec = TargetSpec::one(TargetRule::Filtered {
    base: &GRAVE,
    predicate: &TargetPredicate::Subtype("Human"),
});
const NONHUMAN: TargetSpec = TargetSpec::one(TargetRule::Filtered {
    base: &GRAVE,
    predicate: &TargetPredicate::WithoutSubtype("Human"),
});
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Human",
            targets: TargetPlan::Single(HUMAN),
            program: &[Instruction::RETURN_TO_HAND],
        },
        SpellMode {
            text: "Non-Human",
            targets: TargetPlan::Single(NONHUMAN),
            program: &[Instruction::RETURN_TO_HAND],
        },
        SpellMode {
            text: "Both",
            targets: TargetPlan::Groups(&[HUMAN, NONHUMAN]),
            program: &[Instruction::all_targets(TargetMove::Hand)],
        },
    ]),
    mode_counts: Some(&[1, 1, 2]),
    ..CardRules::EMPTY
};
