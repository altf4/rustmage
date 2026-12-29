// Direct typed rules from the pinned Oracle and XMage sources.
const ENTRY: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::OpponentEntryTapped(16)],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: ENTRY,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::ARTIFACT),
        program: &[Instruction::may(1), Instruction::DESTROY],
    }],
    ..CardRules::EMPTY
};
