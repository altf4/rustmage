pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttachedCreatureUnblockableWithPowerAtMost(3)],
    }],
    activated: &[ActivatedAbility::equip(generic(2))],
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card::from_catalogue_id(5302),
        1,
    )])],
    ..CardRules::EMPTY
};
