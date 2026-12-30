pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::NONLAND_PERMANENT),
        &[
            Instruction::OwnerLibrary(OwnerLibraryChoice::TopOrBottom),
            Instruction::scry(2),
        ],
    ),

    ..CardRules::EMPTY
};
