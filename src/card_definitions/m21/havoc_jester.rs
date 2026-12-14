pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Sacrificed {
            filter: SacrificeFilter {
                kinds: 0,
                other: false,
                keywords: Keywords::NONE,
                nonland: false,
                source_only: false,
                tokens: None,
                subtype: None,
                artifact_enchantment_or_token: false,
            },
            own_turn: false,
        },
        targets: one(TargetRule::Any),
        program: &[Instruction::Damage(1)],
    }],
    ..CardRules::EMPTY
};
