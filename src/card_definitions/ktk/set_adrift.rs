pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::NONLAND_PERMANENT),
        &[Instruction::PutTargetsInLibrary(LibraryPosition::TOP)],
    ),
    extras: &CardExtras {
        has_delve: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
