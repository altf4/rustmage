pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::BLACK),
        &[Instruction::GrantKeywords {
            subject: Subject::Source,
            keywords: Keywords::DEATHTOUCH,
        }],
    )],
    ..CardRules::EMPTY
};
