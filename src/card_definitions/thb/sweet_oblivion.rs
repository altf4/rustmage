pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[Instruction::mill(PlayerSet::Targeted, 4)],
    ),
    extras: &CardExtras {
        escape_cost: Some((ManaCost::with_symbols(3, &[ChoiceColor::Blue]), 4)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
