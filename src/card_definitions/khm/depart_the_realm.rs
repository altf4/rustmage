pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::NONLAND_PERMANENT),
        &[Instruction::RETURN_TO_HAND],
    ),
    extras: &CardExtras {
        foretell_cost: Some(ManaCost::BLUE),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
