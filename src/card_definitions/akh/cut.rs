// Direct typed behavior from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::Creature), &[Instruction::Damage(4)]),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(17611)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
