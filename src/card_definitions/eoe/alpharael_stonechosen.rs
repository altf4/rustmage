pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Ward,
            &[Instruction::CounterRelatedUnlessDiscardRandom],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::VoidActive,
                event: &TriggerCondition::SelfAttacksDefendingPlayer,
            },
            &[Instruction::LoseLifeFraction {
                players: PlayerSet::EventPlayer,
                fraction: LifeFraction::HalfRoundedUp,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
