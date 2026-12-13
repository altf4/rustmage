const NONLAND: TargetRule = TargetRule::Object {
    zone: TargetZone::Battlefield,
    kinds: 0,
    relation: -1,
    other: false,
    nonland: true,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Library",
            targets: one(NONLAND),
            program: &[Instruction::OwnerLibrary],
        },
        SpellMode {
            text: "Hand",
            targets: one(NONLAND),
            program: &[Instruction::ReturnToHand],
        },
        SpellMode {
            text: "Library and hand",
            targets: TargetPlan::Groups(&[TargetSpec::one(NONLAND), TargetSpec::one(NONLAND)]),
            program: &[
                Instruction::SelectGroup(0),
                Instruction::OwnerLibrary,
                Instruction::SelectGroup(1),
                Instruction::ReturnToHand,
            ],
        },
    ]),
    mode_counts: Some(&[1, 1, 2]),
    ..CardRules::EMPTY
};
