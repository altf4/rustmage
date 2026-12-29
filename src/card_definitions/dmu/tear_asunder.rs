pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::ARTIFACT_OR_ENCHANTMENT),
        &[Instruction::EXILE],
    ),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost::with_symbols(1, &[ChoiceColor::Black])),
        kicked_targets: Some(one(TargetRule::NONLAND_PERMANENT)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
