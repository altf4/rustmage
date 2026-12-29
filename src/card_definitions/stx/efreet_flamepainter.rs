pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PlayerDamaged {
            subject: DamageSubject::Source,
            combat_only: true,
            opponent_only: false,
            one_or_more: false,
        },
        targets: one(TargetRule::in_your_graveyard(4 | 8)),
        program: &[Instruction::CastTargetedGraveyardFree],
    }],
    keywords: Keywords::DOUBLE_STRIKE,
    ..CardRules::EMPTY
};
