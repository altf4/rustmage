pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OncePerTurn(&TriggerCondition::Discarded {
            relation: CastRelation::You,
            one_or_more: true,
        }),
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tapped_tokens(
            Card::from_catalogue_id(5258),
            1,
        )],
    }],
    ..CardRules::EMPTY
};
