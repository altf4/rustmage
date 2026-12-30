pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::graveyard(0, TargetRelation::Any)),
        &[
            Instruction::OwnerLibrary(OwnerLibraryChoice::ControllerChoosesTopOrBottom),
            Instruction::create_tokens(Card::from_catalogue_id(5342), 1),
        ],
    ),
    ..CardRules::EMPTY
};
