pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Single(TargetSpec {
            rule: TargetRule::Creature,
            min: 0,
            max: 1,
        }),
        program: &[
            Instruction::Grow {
                subject: Subject::Targets,
                power: -2,
                toughness: 0,
            },
            Instruction::Mill(PlayerSet::TargetController, MillAmount::Fixed(2)),
        ],
    }],
    ..CardRules::EMPTY
};
