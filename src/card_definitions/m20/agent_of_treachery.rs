pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::PERMANENT),
            program: &[Instruction::GainControl {
                subject: Subject::Targets,
                controller: PlayerSet::Controller,
            }],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::at_least(StatValue::ControlledPermanentsOpponentsOwn, 3),
                event: &TriggerCondition::YOUR_END_STEP,
            },
            &[Instruction::draw(3)],
        ),
    ],
    ..CardRules::EMPTY
};
