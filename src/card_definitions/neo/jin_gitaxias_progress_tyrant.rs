const QUALIFY: CastFilter = CastFilter::AnyOf(&[CastFilter::Artifact, CastFilter::InstantSorcery]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::OncePerTurn(&TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: QUALIFY,
                ordinal: None,
            }),
            &[Instruction::COPY_SPELL],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::OncePerTurn(&TriggerCondition::SpellCast {
                relation: CastRelation::Opponent,
                filter: QUALIFY,
                ordinal: None,
            }),
            &[Instruction::CounterRelated],
        ),
    ],
    ..CardRules::EMPTY
};
