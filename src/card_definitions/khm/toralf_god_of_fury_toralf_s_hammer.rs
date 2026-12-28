pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ExcessDamageToCreatureOrPlaneswalker {
            relation: CastRelation::Opponent,
            noncombat_only: true,
            damage_history: &[],
        },
        targets: one(TargetRule::OtherThanEventObject {
            base: &TargetRule::Any,
            excluded: None,
        }),
        program: &[Instruction::Damage(AmountValue::ExcessDamageEventAmount)],
    }],
    ..CardRules::EMPTY
};
