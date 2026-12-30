// Complete Oracle/XMage: qualify the actual caster, then record committed exhaust events.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SpellCast {
                relation: CastRelation::Any,
                filter: CastFilter::CasterOffTurn {
                    filter: &CastFilter::Any,
                },
                ordinal: None,
            },
            &[Instruction::damage_players(PlayerSet::CastingPlayer, 4)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::ExhaustAbilityActivated,
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                1,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
