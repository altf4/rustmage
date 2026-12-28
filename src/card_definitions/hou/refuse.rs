// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Spell),
        &[Instruction::DamageTargetSpellControllerItsManaValue],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(17503)),

        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
