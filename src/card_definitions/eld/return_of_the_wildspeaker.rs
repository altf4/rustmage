pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Draw cards equal to the greatest power among non-Human creatures you control.",
            targets: TargetPlan::NONE,
            program: &[Instruction::Draw(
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
            program: &[Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::YOUR_CREATURES,
                predicates: &[TargetPredicate::WithoutSubtype("Human")],
                effect: BattlefieldGroupEffect::Modify {
                    power: 1,
                    toughness: 1,
                    amount: AmountValue::Fixed(3),
                    keywords: Keywords::NONE,
                },
            }],
        },
    ]),
    ..CardRules::EMPTY
};
