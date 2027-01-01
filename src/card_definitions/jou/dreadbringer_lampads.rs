pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SELF_OR_YOUR_ENCHANTMENT_ENTERS,
        targets: one(TargetRule::CREATURE),
        program: &[Instruction::GrantTargetSelfAbilityUntilEndOfTurn(
            crate::engine::SelfGrantedAbilityKind::Intimidate,
        )],
    }],
    ..CardRules::EMPTY
};
