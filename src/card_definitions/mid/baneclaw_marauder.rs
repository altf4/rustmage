pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfBecomesBlocked,
            &[Instruction::GrowCreaturesBlockingSource {
                power: -1,
                toughness: -1,
            }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::CreatureBlockingSourceDies,
            &[Instruction::LoseLife(
                PlayerSet::EventPlayer,
                AmountValue::Fixed(1),
            )],
        ),
    ],
    extras: &CardExtras {
        bound_face: Some(DayNight::Night),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
