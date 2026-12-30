pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::put_group_counters(
            BattlefieldGroup::YOUR_CREATURES,
            CounterKind::Deathtouch,
            1,
        )]),
        TriggeredAbility::untargeted(
            TriggerCondition::PlayerDamaged {
                subject: DamageSubject::ControlledLegendaryCreatures,
                combat_only: true,
                opponent_only: false,
                one_or_more: false,
            },
            &[Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};
