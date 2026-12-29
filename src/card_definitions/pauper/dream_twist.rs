pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[Instruction::mill(PlayerSet::Targeted, 3)],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost::with_symbols(1, &[ChoiceColor::Blue])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
