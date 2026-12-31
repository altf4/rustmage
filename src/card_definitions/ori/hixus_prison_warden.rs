pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::SourceEnteredThisTurn(true),
            event: &TriggerCondition::PlayerDamaged {
                subject: DamageSubject::CreatureToController,
                combat_only: true,
                opponent_only: false,
                one_or_more: false,
            },
        },
        &[Instruction::ExileEventPermanentUntilSourceLeaves],
    )],
    ..CardRules::EMPTY
};
