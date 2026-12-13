pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    keywords: Keywords::DOUBLE_STRIKE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InstantSorceryCastOrCopied(CastRelation::You),
        targets: one(TargetRule::Filtered {
            base: &TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 1,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            predicate: &TargetPredicate::Nonlegendary,
        }),
        program: &[Instruction::ReturnToHand],
    }],
    ..CardRules::EMPTY
};
