pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledSubtypeAttackAtLeast {
            subtype: "Soldier",
            minimum: 5,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::ModifyCreatures {
            creatures: CreatureSet::YOURS,
            power: 1,
            toughness: 1,
            keywords: Keywords::FLYING,
        }],
    }],
    ..CardRules::EMPTY
};
