pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ATTACHED_COMBAT_DAMAGE_TO_PLAYER,
        &[Instruction::create_tokens(Card(5302), 1)],
    )],
    activated: &[ActivatedAbility::equip(generic(2))],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(1, 0)],
    }],

    ..CardRules::EMPTY
};
