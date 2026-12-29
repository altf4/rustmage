pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    keywords: Keywords::VIGILANCE,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfEntersOrAttacks,
            &[Instruction::draw(1), Instruction::discard(1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::at_least(StatValue::GRAVEYARD_CARDS, 14),
                event: &TriggerCondition::YOUR_UPKEEP,
            },
            &[Instruction::may(1), Instruction::TransformSource],
        ),
    ],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
