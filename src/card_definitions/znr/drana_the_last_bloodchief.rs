pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfAttacksDefendingPlayer,
        &[Instruction::ChooseNonlegendaryGraveyardReturn {
            chooser: PlayerSet::EventPlayer,
            types: &["Vampire"],
            counter: CounterKind::PlusOne,
        }],
    )],
    ..CardRules::EMPTY
};
