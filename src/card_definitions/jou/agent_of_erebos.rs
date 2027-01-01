pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SELF_OR_YOUR_ENCHANTMENT_ENTERS,
        targets: one(TargetRule::PLAYER),
        program: &[Instruction::ExileGraveyard(PlayerSet::Targeted)],
    }],
    ..CardRules::EMPTY
};
