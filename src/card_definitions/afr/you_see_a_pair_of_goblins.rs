pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Charge Them",
            targets: TargetPlan::NONE,
            program: &[Instruction::grow_creatures(CreatureSet::YOURS, 2, 0)],
        },
        SpellMode {
            text: "Befriend Them",
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokens {
                token: Card::from_catalogue_id(5324),
                amount: 2,
                tapped: false,
            }],
        },
    ]),

    ..CardRules::EMPTY
};
