pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::ExileLibrariesFaceDown(PlayerSet::Controller),
        Instruction::ShuffleGraveyardIntoLibrary(PlayerSet::Controller),
    ])],
    extras: &CardExtras {
        devoid: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
