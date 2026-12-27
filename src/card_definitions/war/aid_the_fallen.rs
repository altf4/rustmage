// Direct typed behavior from the pinned Oracle and XMage sources.
const CREATURE: TargetSpec = TargetSpec::one(TargetRule::Object {
    zone: TargetZone::Graveyard,
    kinds: 1,
    relation: 0,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
});
const WALKER: TargetSpec = TargetSpec::one(TargetRule::Object {
    zone: TargetZone::Graveyard,
    kinds: PLANESWALKER_KIND as u8,
    relation: 0,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
});
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Return a creature card",
            targets: TargetPlan::Single(CREATURE),
            program: &[Instruction::ReturnToHand],
        },
        SpellMode {
            text: "Return a planeswalker card",
            targets: TargetPlan::Single(WALKER),
            program: &[Instruction::ReturnToHand],
        },
        SpellMode {
            text: "Return a creature card and a planeswalker card",
            targets: TargetPlan::Groups(&[CREATURE, WALKER]),
            program: &[
                Instruction::ReturnToHand,
                Instruction::SelectGroup(1),
                Instruction::ReturnToHand,
            ],
        },
    ]),
    mode_counts: Some(&[1, 1, 2]),
    ..CardRules::EMPTY
};
