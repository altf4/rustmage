pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::grow_group(
            BattlefieldGroup::Creatures(&[CreatureFilter {
                subtype: Some("Goblin"),
                ..CreatureFilter::YOURS
            }]),
            1,
            1,
        )],
    }],
    ..CardRules::EMPTY
};
