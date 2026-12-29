pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::TRAMPLE,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SourceDealtDamage,
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                1,
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::PlayerDamaged {
                subject: DamageSubject::SourceWithTurnDamageToPlayerAtLeast(10),
                combat_only: false,
                opponent_only: false,
                one_or_more: false,
            },
            &[Instruction::LoseGame(PlayerSet::DamagedPlayer)],
        ),
    ],
    ..CardRules::EMPTY
};
