const CONTROLLED: CreatureFilter = CreatureFilter {
    relation: 0,
    other: false,
    subtype: None,
    keyword: Keywords::NONE,
    attacking: false,
    tokens: None,
    artifact: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Draw cards equal to the greatest power among non-Human creatures you control.",
            targets: TargetPlan::NONE,
            program: &[Instruction::DrawScaled(
                PlayerSet::Controller,
                AmountValue::GreatestCreaturePowerWithoutSubtype {
                    filter: CONTROLLED,
                    subtype: "Human",
                },
            )],
        },
        SpellMode {
            text: "Non-Human creatures you control get +3/+3 until end of turn.",
            targets: TargetPlan::NONE,
            program: &[Instruction::GrowCreaturesScaled {
                filter: CONTROLLED,
                excluding_subtype: Some("Human"),
                amount: AmountValue::Fixed(3),
                power: 1,
                toughness: 1,
            }],
        },
    ]),
    ..CardRules::EMPTY
};
