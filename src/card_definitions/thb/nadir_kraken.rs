pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::CardDrawn {
            relation: CastRelation::You,
            ordinal: None,
        },
        &[
            Instruction::may_pay(&[ResolutionCost::mana(generic(1))], 2),
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
            Instruction::create_tokens(Card(10348), 1),
        ],
    )],
    ..CardRules::EMPTY
};
