pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDamagedBySourceTrackController,
        targets: TargetPlan::NONE,
        program: &[Instruction::SacrificeScaled {
            players: PlayerSet::EventObjectController,
            filter: SacrificeFilter {
                kinds: 0,
                nonland: false,
                other: false,
                keywords: Keywords::NONE,
                source_only: false,
                tokens: None,
                artifact_enchantment_or_token: false,
                subtype: None,
            },
            amount: AmountValue::DamageReceivedAmount,
        }],
    }],
    ..CardRules::EMPTY
};
