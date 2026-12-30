// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    keywords: Keywords::REACH,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SourceDealtCombatDamageToCreature,
            &[Instruction::put_counters(
                Subject::Event,
                CounterKind::MinusOne,
                1,
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::CounterPlacedByYou {
                kind: CounterKind::MinusOne,
                filter: CountFilter::battlefield(CastRelation::Any, CREATURE_KIND),
            },
            &[Instruction::lose_and_gain_life(1)],
        ),
    ],
    ..CardRules::EMPTY
};
