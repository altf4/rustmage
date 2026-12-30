pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::SetPlayersLife {
            players: PlayerSet::Controller,
            value: ResolvedStatValue::Fixed(15),
        }]),
        TriggeredAbility {
            condition: TriggerCondition::YOUR_UPKEEP,
            targets: one(TargetRule::OPPOSING_CREATURE),
            program: &[Instruction::DamageTargetAndTakeItsPowerDamage(15)],
        },
    ],
    ..CardRules::EMPTY
};
