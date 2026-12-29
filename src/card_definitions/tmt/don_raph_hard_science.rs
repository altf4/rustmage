// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility::attacks(&[
        Instruction::GrantNextNoncreatureArtifactAffinity,
    ])],
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(1, &[ChoiceColor::Blue, ChoiceColor::Red]),
            ManaCost::with_symbols(1, &[ChoiceColor::Blue; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
