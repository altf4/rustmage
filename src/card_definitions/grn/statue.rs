// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(CREATURE_KIND | ARTIFACT_KIND | ENCHANTMENT_KIND)),
        &[Instruction::DESTROY],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(11621)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
