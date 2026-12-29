// Complete printed obligations from pinned Oracle and XMage sources.
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Modify,
    fragments: &[StaticAbilityFragment::CreatureGroupBonus {
        filters: &[CreatureFilter::OTHER_YOURS],
        stats: Stats {
            power: 1,
            toughness: 1,
        },
    }],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::Recruit { token: Card(5241) }],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::NONE,
            program: &[Instruction::Recruit { token: Card(5241) }],
        },
    ],
    static_groups: GROUPS,
    extras: &CardExtras {
        self_cast_timing: Some(SelfCastTiming::ControlSubtype("Human")),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
