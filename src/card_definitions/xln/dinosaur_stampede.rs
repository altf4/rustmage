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
            Instruction::affect_group(
                &[BattlefieldFilter {
                    subtype: Some("Dinosaur"),
                    ..BattlefieldFilter::YOURS
                }],
                BattlefieldGroupEffect::Grant(Keywords::TRAMPLE),
            ),
        ],
    ),
    ..CardRules::EMPTY
};
