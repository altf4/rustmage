// Direct typed behavior; complete Oracle body and pinned XMage sources reviewed.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::grow_group(BattlefieldGroup::YOUR_CREATURES, 1, 0),
            Instruction::grant_group(
                BattlefieldGroup::Creatures(&[CreatureFilter {
                    subtype: Some("Kithkin"),
                    ..CreatureFilter::YOURS
                }]),
                Keywords::FIRST_STRIKE,
            ),
        ],
    }],
    ..CardRules::EMPTY
};
