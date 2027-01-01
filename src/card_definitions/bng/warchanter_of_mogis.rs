pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfBecomesUntapped,
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::GrantTargetSelfAbilityUntilEndOfTurn(
            crate::engine::SelfGrantedAbilityKind::Intimidate,
        )],
    }],
    ..CardRules::EMPTY
};
