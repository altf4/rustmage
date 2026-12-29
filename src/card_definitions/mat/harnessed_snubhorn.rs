pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
    keywords: Keywords::VIGILANCE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PlayerDamaged {
            subject: DamageSubject::Source,
            combat_only: true,
            opponent_only: false,
            one_or_more: false,
        },
        targets: one(TargetRule::in_your_graveyard(16 | 32)),
        program: &[Instruction::return_targets(ReturnSpec::OWNER)],
    }],
    ..CardRules::EMPTY
};
