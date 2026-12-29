pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::in_your_graveyard(1)),
        &[Instruction::ReturnTargets(
            ReturnSpec::YOUR_CONTROL.with_counter(CounterKind::Lifelink, 1),
        )],
    ),
    ..CardRules::EMPTY
};
