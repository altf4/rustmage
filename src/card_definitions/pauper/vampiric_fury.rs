pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ModifyCreatures {
            creatures: CreatureSet::Matching(&[CreatureFilter {
                subtype: Some("Vampire"),
                ..CreatureFilter::YOURS
            }]),
            power: 2,
            toughness: 0,
            keywords: Keywords::FIRST_STRIKE,
        }],
    ),
    ..CardRules::EMPTY
};
