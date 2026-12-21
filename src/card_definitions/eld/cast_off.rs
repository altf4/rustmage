pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::DestroyCreaturesWithoutSubtype("Giant")],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card::from_catalogue_id(10380)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
