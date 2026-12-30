pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::up_to(1, TargetRule::CREATURE),
            program: &[Instruction::Suspect {
                subject: Subject::Targets,
            }],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::ControlledCreatureAttacksWithKeyword(Keywords::MENACE),
            &[Instruction::create_tokens(Card(5302), 1)],
        ),
    ],
    ..CardRules::EMPTY
};
