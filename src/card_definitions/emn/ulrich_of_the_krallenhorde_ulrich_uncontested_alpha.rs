pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEntersOrTransforms,
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::grow(Subject::Targets, 4, 4)],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::NoSpellsCastLastTurn,
                event: &TriggerCondition::EACH_UPKEEP,
            },
            &[Instruction::TransformSource],
        ),
    ],
    extras: &CardExtras::TRANSFORMING,
    ..CardRules::EMPTY
};
