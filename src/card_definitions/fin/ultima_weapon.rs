pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::EquippedAttacks,
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[Instruction::DESTROY],
    }],
    activated: &[ActivatedAbility::equip(generic(7))],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(7, 7)],
    }],
    ..CardRules::EMPTY
};
