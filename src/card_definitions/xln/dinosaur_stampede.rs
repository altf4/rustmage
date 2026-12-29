pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::grow_group(
                BattlefieldGroup::Creatures(&[CreatureFilter {
                    attacking: true,
                    ..CreatureFilter::ANY
                }]),
                2,
                0,
            ),
            Instruction::grant_group(
                BattlefieldGroup::Matching(&[BattlefieldFilter {
                    subtype: Some("Dinosaur"),
                    ..BattlefieldFilter::YOURS
                }]),
                Keywords::TRAMPLE,
            ),
        ],
    ),
    ..CardRules::EMPTY
};
