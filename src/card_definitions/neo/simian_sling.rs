pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::NONE,
    activated: &ActivatedAbility::reconfigure(ManaCost {
        generic: 2,
        colored: [0, 0, 0, 0, 0, 0],
    }),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(1, 1)],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SourceOrEquippedCreatureBecomesBlocked,
        targets: TargetPlan::NONE,
        program: &[Instruction::EventObjectDamagePlayers(
            PlayerSet::EventPlayer,
            1,
        )],
    }],
    ..CardRules::EMPTY
};
