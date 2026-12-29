pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_BLACK,
        ActivatedAbility::tap(&[Instruction::GrantCreatureGraveyardCastThisTurn {
            entry_counter: Some(CounterKind::Finality),
            additional_types: &["Vampire"],
        }]),
    ],
    ..CardRules::EMPTY
};
