pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Draw cards equal to the greatest power among non-Human creatures you control.",
            targets: TargetPlan::NONE,
            program: &[Instruction::DrawScaled(
                PlayerSet::Controller,
                AmountValue::GreatestCreaturePowerWithoutSubtype {
                    filter: CreatureFilter::YOURS,
                    subtype: "Human",
                },
            )],
        },
        SpellMode {
            text: "Non-Human creatures you control get +3/+3 until end of turn.",
            targets: TargetPlan::NONE,
            program: &[Instruction::GrowCreaturesScaled {
                filter: CreatureFilter::YOURS,
                excluding_subtype: Some("Human"),
                amount: AmountValue::Fixed(3),
                power: 1,
                toughness: 1,
            }],
        },
    ]),
    ..CardRules::EMPTY
};
