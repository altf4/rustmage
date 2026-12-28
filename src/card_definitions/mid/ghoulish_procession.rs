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
        program: &[Instruction::create_tokens(Card::from_catalogue_id(8111), 1)],
    }],
    ..CardRules::EMPTY
};
