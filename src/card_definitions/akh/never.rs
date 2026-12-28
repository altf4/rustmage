// Direct typed behavior from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(1 | PLANESWALKER_KIND as u8)),
        &[Instruction::Destroy],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(17643)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
