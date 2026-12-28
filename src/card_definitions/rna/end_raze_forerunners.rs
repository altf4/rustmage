pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 7),
    keywords: Keywords::VIGILANCE
        .union(Keywords::TRAMPLE)
        .union(Keywords::HASTE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::ModifyCreatures {
            creatures: CreatureSet::OTHER_YOURS,
            power: 2,
            toughness: 2,
            keywords: Keywords::VIGILANCE.union(Keywords::TRAMPLE),
        }],
    }],
    ..CardRules::EMPTY
};
