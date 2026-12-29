pub(in crate::cards) const RULES: CardRules = CardRules {
    deck_limit: None,
    effect: Effect::Emblem,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::InstantSorcery,
            ordinal: None,
        },
        &[
            Instruction::MayPayMana {
                cost: generic(2),
                skip: 1,
            },
            Instruction::COPY_SPELL,
        ],
    )],
    ..CardRules::EMPTY
};
