pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::ModifyCreatures {
            creatures: CreatureSet::YOURS,
            power: 1,
            toughness: 1,
            keywords: Keywords::VIGILANCE,
        }],
    }],

    ..CardRules::EMPTY
};
