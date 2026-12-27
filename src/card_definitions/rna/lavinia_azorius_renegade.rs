pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OpponentNoncreatureSpellManaValueLimitedByLands],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::Opponent,
            filter: CastFilter::NoManaSpent,
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::CounterRelated],
    }],
    ..CardRules::EMPTY
};
