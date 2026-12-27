pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::MAX_ONE_BLOCKER,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PlayerDamaged {
            subject: DamageSubject::Source,
            combat_only: true,
            opponent_only: false,
            one_or_more: false,
        },
        targets: one(TargetRule::DamagedPlayerPermanent { kinds: 16 | 32 }),
        program: &[Instruction::Destroy],
    }],
    ..CardRules::EMPTY
};
