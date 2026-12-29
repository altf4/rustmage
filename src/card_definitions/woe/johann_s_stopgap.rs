pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::NONLAND_PERMANENT),
        &[Instruction::RETURN_TO_HAND, Instruction::draw(1)],
    ),
    extras: &CardExtras {
        bargain_reduction: Some(2),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
