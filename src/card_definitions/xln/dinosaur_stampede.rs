pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::grow_creatures(
                CreatureSet::Matching(&[CreatureFilter {
                    attacking: true,
                    ..CreatureFilter::ANY
                }]),
                2,
                0,
            ),
            Instruction::GrantPermanentGroupKeywords {
                filters: &[BattlefieldFilter {
                    kinds: 0,
                    relation: 0,
                    nonland: false,
                    tapped: None,
                    without: Keywords::NONE,
                    subtype: Some("Dinosaur"),
                    max_mana: u32::MAX,
                }],
                keywords: Keywords::TRAMPLE,
            },
        ],
    ),
    ..CardRules::EMPTY
};
