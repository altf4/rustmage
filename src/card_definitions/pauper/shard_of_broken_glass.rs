pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::AttachedAttacks,
        &[
            Instruction::may(1),
            Instruction::mill(PlayerSet::Controller, 2),
        ],
    )],
    activated: &[ActivatedAbility::equip(generic(1))],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(1, 0)],
    }],

    ..CardRules::EMPTY
};
