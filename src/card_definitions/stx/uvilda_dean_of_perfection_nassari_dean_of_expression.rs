pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::tap(&[
        Instruction::MayExileHandCardWithCountdown {
            kinds: INSTANT_OR_SORCERY,
            counter: CounterKind::Refine,
            amount: 3,
            generic_reduction: 4,
        },
    ])],
    ..CardRules::EMPTY
};
