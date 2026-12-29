pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        targets: TargetPlan::NONE,
        program: &[Instruction::Mill(PlayerSet::Each, MillAmount::Fixed(1))],
    }],
    ..CardRules::EMPTY
};
