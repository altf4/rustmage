pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::FIRST_STRIKE
        .union(Keywords::TRAMPLE)
        .union(Keywords::LIFELINK),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        targets: TargetPlan::NONE,
        program: &[Instruction::DoubleDamageToDamagedPlayerUntilNextTurn],
    }],
    ..CardRules::EMPTY
};
