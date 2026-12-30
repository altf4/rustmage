// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        has_improvise: true,
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Red])),
        &[Instruction::grow(Subject::Source, 2, 0)],
    )],
    ..CardRules::EMPTY
};
