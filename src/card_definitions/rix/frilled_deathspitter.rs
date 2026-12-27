pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDamaged,
        targets: one(TargetRule::Union(&[
            TargetRule::Player {
                opponent_only: true,
            },
            object(PLANESWALKER_KIND as u8),
        ])),
        program: &[Instruction::Damage(2)],
    }],
    ..CardRules::EMPTY
};
