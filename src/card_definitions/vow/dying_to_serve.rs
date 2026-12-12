pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OncePerTurn(&TriggerCondition::Discarded {
            relation: CastRelation::You,
            one_or_more: true,
        }),
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokens {
            token: Card::from_catalogue_id(5258),
            amount: 1,
            tapped: true,
        }],
    }],
    ..CardRules::EMPTY
};
