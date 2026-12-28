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
const AURA: TargetSpec = TargetSpec::one(TargetRule::Filtered {
    base: &TargetRule::Object {
        zone: TargetZone::Graveyard,
        kinds: 32,
        relation: 0,
        other: false,
        nonland: false,
        tapped: false,
        min_mana: 0,
        max_mana: u32::MAX,
    },
    predicate: &TargetPredicate::Subtype("Aura"),
});
const RETURN: Instruction = Instruction::ReturnTargets(ReturnSpec::OWNER);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Return a creature",
            targets: TargetPlan::Single(CREATURE),
            program: &[RETURN],
        },
        SpellMode {
            text: "Return an Aura",
            targets: TargetPlan::Single(AURA),
            program: &[RETURN],
        },
        SpellMode {
            text: "Return a creature, then an Aura",
            targets: TargetPlan::Groups(&[CREATURE, AURA]),
            program: &[RETURN, Instruction::SelectGroup(1), RETURN],
        },
    ]),
    mode_counts: Some(&[1, 1, 2]),
    ..CardRules::EMPTY
};
