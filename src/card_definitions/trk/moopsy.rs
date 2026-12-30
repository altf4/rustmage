// Pinned Oracle and XMage: paid reach lasts through the current turn.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::DEATHTOUCH,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(2)),
        &[Instruction::GrantKeywords {
            subject: Subject::Source,
            keywords: Keywords::REACH,
        }],
    )],
    ..CardRules::EMPTY
};
