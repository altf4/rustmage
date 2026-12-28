// Direct typed rules from the pinned Oracle and XMage sources.
const ENTRY: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::OpponentEntryTapped(0, 16)],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: ENTRY,
    extras: &CardExtras {
        opponent_entry_tapped: 16,
        static_ability_groups: ENTRY,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(object(16)),
        program: &[Instruction::May { skip: 1 }, Instruction::Destroy],
    }],
    ..CardRules::EMPTY
};
