// Typed implementation from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            alternatives: &[ManaCost::with_symbols(1, &[ChoiceColor::Green])],
            ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black]))
        },
        &[Instruction::GrantKeywords {
            subject: Subject::Source,
            keywords: Keywords::DEATHTOUCH,
        }],
    )],
    ..CardRules::EMPTY
};
