const HUMAN: TargetSpec = TargetSpec::one(TargetRule::Filtered {
    base: &TargetRule::creature_you_control(),
    predicate: &TargetPredicate::Subtype("Human"),
});
const NONHUMAN: TargetSpec = TargetSpec::one(TargetRule::Filtered {
    base: &TargetRule::creature_you_control(),
    predicate: &TargetPredicate::WithoutSubtype("Human"),
});
const BOOST: Instruction = Instruction::Grow {
    subject: Subject::Targets,
    power: 1,
    toughness: 1,
};
const PROTECT: Instruction = Instruction::GrantKeywords {
    subject: Subject::Targets,
    keywords: Keywords::INDESTRUCTIBLE,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Protect a Human",
            targets: TargetPlan::Single(HUMAN),
            program: &[BOOST, PROTECT],
        },
        SpellMode {
            text: "Protect a non-Human",
            targets: TargetPlan::Single(NONHUMAN),
            program: &[BOOST, PROTECT],
        },
        SpellMode {
            text: "Protect both creatures",
            targets: TargetPlan::Groups(&[HUMAN, NONHUMAN]),
            program: &[BOOST, PROTECT, Instruction::SelectGroup(1), BOOST, PROTECT],
        },
    ]),
    mode_counts: Some(&[1, 1, 2]),
    ..CardRules::EMPTY
};
