pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::ARTIFACT_OR_ENCHANTMENT),
        &[Instruction::DESTROY],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost::with_symbols(4, &[ChoiceColor::White; 2])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
