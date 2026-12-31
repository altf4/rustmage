pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::LANDFALL,
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[
            Instruction::Tap(Subject::Targets),
            Instruction::IfEventObjectSubtype {
                subtype: "Island",
                skip: 1,
            },
            Instruction::PreventNextControllerUntap(Subject::Targets),
        ],
    }],
    ..CardRules::EMPTY
};
