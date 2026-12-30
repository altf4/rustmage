pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[Instruction::CreateRole {
                token: Card(5248),
                subject: Subject::Targets,
            }],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::at_least(StatValue::ControlledEnchantedCreatures, 1),
                event: &TriggerCondition::AtStep {
                    step: TriggerStep::Draw,
                    relation: CastRelation::You,
                },
            },
            &[Instruction::lose_life(1), Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};
