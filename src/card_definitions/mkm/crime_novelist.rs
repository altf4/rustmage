pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Sacrificed {
            filter: SacrificeFilter::ARTIFACT,
            own_turn: false,
        },
        &[
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
            Instruction::AddMana(ManaProduction::colored(ChoiceColor::Red, 1)),
        ],
    )],
    ..CardRules::EMPTY
};
