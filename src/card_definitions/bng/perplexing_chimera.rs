pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::Opponent,
            filter: CastFilter::Any,
            ordinal: None,
        },
        &[
            Instruction::may_if(OptionalCondition::SourceCanExchangeWithCastSpell, 1),
            Instruction::ExchangeControlWithCastSpell,
        ],
    )],
    ..CardRules::EMPTY
};
