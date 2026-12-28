const OWN: TargetRule = TargetRule::Object {
    zone: TargetZone::Battlefield,
    kinds: 1 | 16,
    relation: 0,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};
const GRAVEYARD: TargetRule = TargetRule::Object {
    zone: TargetZone::Graveyard,
    kinds: 1 | 16,
    relation: 0,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: 3,
};
const BLINK: Instruction = Instruction::BlinkImmediately {
    counter: None,
    tapped: false,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Blink a controlled artifact or creature",
            targets: one(OWN),
            program: &[BLINK],
        },
        SpellMode {
            text: "Return an artifact or creature from your graveyard",
            targets: one(GRAVEYARD),
            program: &[Instruction::ReturnTargets(ReturnSpec::OWNER)],
        },
        SpellMode {
            text: "Choose both",
            targets: TargetPlan::Groups(&[TargetSpec::one(OWN), TargetSpec::one(GRAVEYARD)]),
            program: &[
                BLINK,
                Instruction::SelectGroup(1),
                Instruction::ReturnTargets(ReturnSpec::OWNER),
            ],
        },
    ]),
    mode_counts: Some(&[1, 1, 2]),
    ..CardRules::EMPTY
};
