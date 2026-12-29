pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::grow_group(
            BattlefieldGroup::Creatures(&[CreatureFilter {
                subtype: Some("Human"),
                ..CreatureFilter::YOURS
            }]),
            1,
            0,
        )],
    }],
    ..CardRules::EMPTY
};
