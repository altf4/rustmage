pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::up_to(1, TargetRule::OTHER_CREATURE_YOU_CONTROL),
            program: &[Instruction::Suspect {
                subject: Subject::Targets,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::attack_with(1, AttackerFilter::Suspected),
            targets: TargetPlan::NONE,
            program: &[Instruction::surveil(1)],
        },
    ],
    ..CardRules::EMPTY
};
