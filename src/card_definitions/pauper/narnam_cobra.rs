pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::GREEN),
        &[Instruction::GrantKeywords {
            subject: Subject::Source,
            keywords: Keywords::DEATHTOUCH,
        }],
    )],
    ..CardRules::EMPTY
};
