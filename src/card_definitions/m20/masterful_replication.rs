pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Create two 3/3 colorless Golem artifact creature tokens.",
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokens {
                token: Card::from_catalogue_id(5273),
                amount: 2,
                tapped: false,
            }],
        },
        SpellMode {
            text: "Each other artifact you control becomes a copy of target artifact you control until end of turn.",
            targets: one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 16,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
            program: &[Instruction::CopyTargetToOtherControlledArtifactsUntilEndOfTurn],
        },
    ]),
    ..CardRules::EMPTY
};
