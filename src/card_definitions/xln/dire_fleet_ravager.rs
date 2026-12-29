pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::MENACE.union(Keywords::DEATHTOUCH),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::LoseThirdLifeRoundedUp(PlayerSet::Each),
    ])],
    ..CardRules::EMPTY
};
