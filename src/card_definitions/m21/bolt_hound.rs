pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::HASTE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::grow_group(
            BattlefieldGroup::YOUR_OTHER_CREATURES,
            1,
            0,
        )],
    }],
    ..CardRules::EMPTY
};
