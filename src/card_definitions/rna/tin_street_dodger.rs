// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::HASTE,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Red])),
        &[Instruction::RequireBlockersWithKeywordsThisTurn {
            subject: Subject::Source,
            keywords: Keywords::DEFENDER,
        }],
    )],
    ..CardRules::EMPTY
};
