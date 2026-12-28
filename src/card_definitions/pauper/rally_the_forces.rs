pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ModifyCreatures {
            creatures: CreatureSet::Matching(&[CreatureFilter {
                attacking: true,
                ..CreatureFilter::ANY
            }]),
            power: 1,
            toughness: 0,
            keywords: Keywords::FIRST_STRIKE,
        }],
    ),
    ..CardRules::EMPTY
};
