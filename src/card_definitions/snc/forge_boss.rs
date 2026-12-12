pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OncePerTurn(&TriggerCondition::Sacrificed {
            filter: SacrificeFilter {
                kinds: 1,
                nonland: false,
                source_only: false,
                other: true,
                subtype: None,
                tokens: None,
                artifact_enchantment_or_token: false,
                keywords: Keywords::NONE,
            },
            own_turn: false,
        }),
        targets: TargetPlan::NONE,
        program: &[Instruction::DamagePlayers(PlayerSet::Opponent, 2)],
    }],
    ..CardRules::EMPTY
};
