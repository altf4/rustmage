pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ModifyCreatures {
            creatures: CreatureSet::YOURS,
            power: 2,
            toughness: 2,
            keywords: Keywords::TRAMPLE,
        }],
    ),
    ..CardRules::EMPTY
};
