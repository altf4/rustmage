pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::CANT_BE_BLOCKED,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Noncreature,
                ordinal: None,
            },
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::Oil,
                1,
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
            &[
                Instruction::MayPaySourceCounters {
                    kind: CounterKind::Oil,
                    amount: 2,
                    skip: 1,
                },
                Instruction::CopyNextInstantSorcery { ability: 2 },
            ],
        ),
        TriggeredAbility::DELAYED_SPELL_COPY,
    ],
    ..CardRules::EMPTY
};
