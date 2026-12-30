pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(8, 8),
    keywords: Keywords::TRAMPLE.union(Keywords::HASTE),
    activated: &[ActivatedAbility::cycling(ManaCost::with_symbols(
        1,
        &[ChoiceColor::Red],
    ))],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfCycled,
        &[Instruction::ShuffleCycledSourceOrEnter {
            name: "Yidaro, Wandering Monster",
            minimum: 4,
        }],
    )],
    ..CardRules::EMPTY
};
