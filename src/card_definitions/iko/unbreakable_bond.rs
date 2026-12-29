pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::in_your_graveyard(CREATURE_KIND)),
        &[Instruction::return_targets(
            ReturnSpec::YOUR_CONTROL.with_counter(CounterKind::Lifelink, 1),
        )],
    ),
    ..CardRules::EMPTY
};
