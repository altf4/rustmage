pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OncePerTurn(&TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Noncreature,
            ordinal: None,
        }),
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokens {
            token: Card(5342),
            amount: 1,
            tapped: false,
        }],
    }],
    ..CardRules::EMPTY
};
