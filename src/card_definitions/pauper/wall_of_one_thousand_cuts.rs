pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    keywords: Keywords::DEFENDER.union(Keywords::FLYING),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::WHITE),
        &[Instruction::AttackWithoutDefenderThisTurn],
    )],
    ..CardRules::EMPTY
};
