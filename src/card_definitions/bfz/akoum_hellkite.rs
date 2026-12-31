pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::LANDFALL,
        targets: one(TargetRule::Any),
        program: &[
            Instruction::IfEventObjectSubtype {
                subtype: "Mountain",
                skip: 2,
            },
            Instruction::damage(2),
            Instruction::Skip(1),
            Instruction::damage(1),
        ],
    }],
    ..CardRules::EMPTY
};
