pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::grow_group(
            BattlefieldGroup::Creatures(&[CreatureFilter {
                other: true,
                subtype: Some("Mercenary"),
                ..CreatureFilter::ANY
            }]),
            1,
            1,
        )],
    }],
    ..CardRules::EMPTY
};
