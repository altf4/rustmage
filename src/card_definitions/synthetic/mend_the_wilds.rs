pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::in_your_graveyard(PERMANENT_KINDS)),
        &[Instruction::PutTargetsInLibrary(LibraryPosition::TOP)],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(5109)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
