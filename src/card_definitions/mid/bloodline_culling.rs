pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Target creature gets -5/-5 until end of turn.",
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
            program: &[Instruction::Grow {
                subject: Subject::Targets,
                power: -5,
                toughness: -5,
            }],
        },
        SpellMode {
            text: "Creature tokens get -2/-2 until end of turn.",
            targets: TargetPlan::NONE,
            program: &[Instruction::grow_creatures(
                CreatureSet::Matching(&[CreatureFilter {
                    tokens: Some(true),
                    ..CreatureFilter::ANY
                }]),
                -2,
                -2,
            )],
        },
    ]),
    ..CardRules::EMPTY
};
