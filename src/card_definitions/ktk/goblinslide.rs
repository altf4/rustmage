pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Noncreature,
            ordinal: None,
        },
        &[
            Instruction::may_pay_generic::<1>(1),
            Instruction::create_tokens(Card::from_catalogue_id(19314), 1),
        ],
    )],
    ..CardRules::EMPTY
};
