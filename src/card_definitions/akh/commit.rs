pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::SPELL,
            TargetRule::NONLAND_PERMANENT,
        ])),
        &[Instruction::PutTargetsInLibrary(LibraryPosition::FromTop(
            2,
        ))],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(17557)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
