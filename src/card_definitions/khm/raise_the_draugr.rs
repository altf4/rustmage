const GRAVE_CREATURE: TargetRule = TargetRule::Object {
    zone: TargetZone::Graveyard,
    kinds: 1,
    relation: 0,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "One creature",
            targets: one(GRAVE_CREATURE),
            program: &[Instruction::ReturnToHand],
        },
        SpellMode {
            text: "Two creatures with a shared type",
            targets: TargetPlan::Single(TargetSpec {
                rule: TargetRule::Grouped {
                    base: &GRAVE_CREATURE,
                    constraint: TargetGroupConstraint::SharedCreatureType,
                },
                min: 2,
                max: 2,
            }),
            program: &[Instruction::ReturnToHand],
        },
    ]),
    ..CardRules::EMPTY
};
