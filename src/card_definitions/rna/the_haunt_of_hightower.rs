// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING.union(Keywords::LIFELINK),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfAttacksDefendingPlayer,
            &[Instruction::discard_from(
                PlayerSet::EventPlayer,
                AmountValue::Fixed(1),
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::CardEntersGraveyard(CastRelation::Opponent),
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                1,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
