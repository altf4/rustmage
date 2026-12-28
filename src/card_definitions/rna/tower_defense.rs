pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ModifyCreatures {
            creatures: CreatureSet::YOURS,
            power: 0,
            toughness: 5,
            keywords: Keywords::REACH,
        }],
    ),
    ..CardRules::EMPTY
};
