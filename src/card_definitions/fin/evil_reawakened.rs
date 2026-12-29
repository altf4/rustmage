pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::in_your_graveyard(CREATURE_KIND)),
        &[Instruction::ReturnToBattlefieldWithCounters(&[(
            CounterKind::PlusOne,
            2,
        )])],
    ),
    ..CardRules::EMPTY
};
