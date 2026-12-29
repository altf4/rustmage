pub(in crate::cards) const RULES: CardRules = CardRules {
    deck_limit: None,
    effect: Effect::Emblem,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Colors {
                filter: &CastFilter::Any,
                mask: colors::RED,
            },
            ordinal: None,
        },
        targets: one(TargetRule::Any),
        program: &[Instruction::damage_amount(AmountValue::ManaSpent)],
    }],
    ..CardRules::EMPTY
};
