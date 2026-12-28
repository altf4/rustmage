pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::CreateTokens {
                token: Card::from_catalogue_id(5241),
                amount: 2,
                tapped: false,
            },
            Instruction::grant_creatures(
                CreatureSet::Matching(&[CreatureFilter {
                    subtype: Some("Human"),
                    ..CreatureFilter::YOURS
                }]),
                Keywords::HASTE,
            ),
        ],
    ),
    ..CardRules::EMPTY
};
