// Direct typed behavior from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE_OR_PLANESWALKER),
        &[Instruction::DESTROY],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(17643)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
