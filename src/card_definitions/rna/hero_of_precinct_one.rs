pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Multicolored,
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(Card(5254), 1)],
    }],

    ..CardRules::EMPTY
};
