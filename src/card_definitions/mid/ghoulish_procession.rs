pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OncePerTurn(&TriggerCondition::CreatureDiesBatch {
            filter: CreatureFilter {
                tokens: Some(false),
                ..CreatureFilter::ANY
            },
        }),
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokens {
            token: Card::from_catalogue_id(8111),
            amount: 1,
            tapped: false,
        }],
    }],
    ..CardRules::EMPTY
};
