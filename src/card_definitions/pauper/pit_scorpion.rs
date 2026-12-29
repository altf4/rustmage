pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::PlayerDamaged {
            subject: DamageSubject::Source,
            combat_only: false,
            opponent_only: false,
            one_or_more: false,
        },
        &[Instruction::AddPoison(PlayerSet::DamagedPlayer, 1)],
    )],
    ..CardRules::EMPTY
};
