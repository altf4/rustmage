pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::DEATHTOUCH,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
            targets: TargetPlan::NONE,
            program: &[Instruction::LoseHalfLifeRoundedUp(PlayerSet::DamagedPlayer)],
        },
        TriggeredAbility {
            condition: TriggerCondition::ReturnDeath(ReturnDeathFilter::SourceWithoutCounters),
            targets: TargetPlan::NONE,
            program: &[Instruction::ReturnFromDeath(
                ReturnSpec::OWNER
                    .tapped()
                    .with_counter(CounterKind::Stun, 2),
            )],
        },
    ],
    ..CardRules::EMPTY
};
