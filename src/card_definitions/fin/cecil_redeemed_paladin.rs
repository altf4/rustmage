pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::LIFELINK,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::grant_group(
            BattlefieldGroup::OTHER_ATTACKERS,
            Keywords::INDESTRUCTIBLE,
        )],
    }],
    ..CardRules::EMPTY
};
