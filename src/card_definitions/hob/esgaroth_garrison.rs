// Complete printed behavior from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 5),
    keywords: Keywords::NONE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Recruit { token: Card(5241) }],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Cda,
        fragments: &[StaticAbilityFragment::DynamicStats(DynamicStats {
            power: Some(StatExpr {
                value: StatValue::Count(CountFilter::controlled(CREATURE_KIND)),
                multiplier: 1,
                offset: 0,
            }),
            toughness: None,
        })],
    }],
    ..CardRules::EMPTY
};
