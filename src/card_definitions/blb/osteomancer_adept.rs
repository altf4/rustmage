pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::DEATHTOUCH,
    activated: &[ActivatedAbility::tap(&[
        Instruction::GrantCreatureGraveyardForageThisTurn {
            entry_counter: Some(CounterKind::Finality),
        },
    ])],
    ..CardRules::EMPTY
};
