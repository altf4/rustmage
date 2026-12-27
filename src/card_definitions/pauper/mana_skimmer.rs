pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PlayerDamaged {
            subject: DamageSubject::Source,
            combat_only: false,
            opponent_only: false,
            one_or_more: false,
        },
        targets: one(TargetRule::DamagedPlayerPermanent { kinds: 2 }),
        program: &[
            Instruction::Tap,
            Instruction::PreventNextControllerUntap(Subject::Targets),
        ],
    }],
    ..CardRules::EMPTY
};
