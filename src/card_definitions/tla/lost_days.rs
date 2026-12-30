// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(CREATURE_KIND | ENCHANTMENT_KIND)),
        &[
            Instruction::OwnerLibrary(OwnerLibraryChoice::SecondOrBottom),
            Instruction::create_tokens(Card(5296), 1),
        ],
    ),
    ..CardRules::EMPTY
};
