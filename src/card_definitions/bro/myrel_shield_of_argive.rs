pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::StaticCastRestriction(3)],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokens {
            players: PlayerSet::Controller,
            token: Card(6973),
            amount: AmountValue::Stat(StatValue::Count(CountFilter {
                subtype: Some("Soldier"),
                ..CountFilter::controlled(0)
            })),
            tapped: false,
        }],
    }],
    ..CardRules::EMPTY
};
