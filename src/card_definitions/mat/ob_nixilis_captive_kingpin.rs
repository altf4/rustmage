pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::FLYING.union(Keywords::TRAMPLE),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LifeLostExactly {
            relation: CastRelation::Opponent,
            amount: 1,
        },
        &[
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
            Instruction::exile_for_play(AmountValue::Fixed(1), ExileWindow::UntilNextEndStep),
        ],
    )],
    ..CardRules::EMPTY
};
