pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(8)),
        &[Instruction::damage_players(PlayerSet::Opponent, 4)],
    )],
    ..CardRules::EMPTY
};
