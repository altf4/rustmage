pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::DEATHTOUCH,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
            &[Instruction::LoseLifeFraction {
                players: PlayerSet::DamagedPlayer,
                fraction: LifeFraction::HalfRoundedUp,
            }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::ReturnDeath(ReturnDeathFilter::SourceWithoutCounters),
            &[Instruction::ReturnFromDeath(
                ReturnSpec::OWNER
                    .tapped()
                    .with_counter(CounterKind::Stun, 2),
            )],
        ),
    ],
    ..CardRules::EMPTY
};
