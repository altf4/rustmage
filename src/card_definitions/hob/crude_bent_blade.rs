pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPONENT),
        program: &[Instruction::sacrifice(
            PlayerSet::Targeted,
            SacrificeFilter::CREATURE,
            1,
        )],
    }],
    activated: &[ActivatedAbility::equip(generic(2))],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(2, 1)],
    }],
    ..CardRules::EMPTY
};
