pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::PlayerDamaged {
            subject: DamageSubject::AnyNoncombatSources,
            combat_only: false,
            opponent_only: true,
            one_or_more: false,
        },
        &[Instruction::grow_group(
            BattlefieldGroup::YOUR_CREATURES,
            1,
            0,
        )],
    )],
    ..CardRules::EMPTY
};
