pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::Single(TargetSpec {
                rule: TargetRule::Creature,
                min: 0,
                max: 1,
            }),
            program: &[Instruction::Suspect {
                subject: Subject::Targets,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::ControlledCreatureAttacksWithKeyword(Keywords::MENACE),
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card(5302), 1)],
        },
    ],
    ..CardRules::EMPTY
};
