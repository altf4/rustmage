pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::CANT_BLOCK,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OncePerTurn(&TriggerCondition::Sacrificed {
            filter: SacrificeFilter {
                kinds: 0,
                keywords: Keywords::NONE,
                nonland: false,
                source_only: false,
                other: false,
                subtype: Some("Blood"),
                tokens: Some(true),
                artifact_enchantment_or_token: false,
            },
            own_turn: false,
        }),
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        program: &[Instruction::PreventTargetsBlockingThisTurn],
    }],
    ..CardRules::EMPTY
};
