// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::grow_group(
            BattlefieldGroup::Creatures(&[CreatureFilter {
                other: true,
                attacking: true,
                ..CreatureFilter::ANY
            }]),
            1,
            0,
        )],
    }],
    ..CardRules::EMPTY
};
