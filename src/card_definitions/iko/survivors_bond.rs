const GRAVE: TargetRule = TargetRule::Object {
    zone: TargetZone::Graveyard,
    kinds: 1,
    relation: 0,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};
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
            program: &[Instruction::ReturnToHand],
        },
        SpellMode {
            text: "Non-Human",
            targets: TargetPlan::Single(NONHUMAN),
            program: &[Instruction::ReturnToHand],
        },
        SpellMode {
            text: "Both",
            targets: TargetPlan::Groups(&[HUMAN, NONHUMAN]),
            program: &[Instruction::ReturnAllTargetsToHand],
        },
    ]),
    mode_counts: Some(&[1, 1, 2]),
    ..CardRules::EMPTY
};
