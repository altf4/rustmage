pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::CANT_BLOCK,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OncePerTurn(&TriggerCondition::Sacrificed {
            filter: SacrificeFilter {
                subtype: Some("Blood"),
                tokens: Some(true),
                ..SacrificeFilter::ANY
            },
            own_turn: false,
        }),
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        program: &[Instruction::PreventTargetsBlockingThisTurn],
    }],
    ..CardRules::EMPTY
};
