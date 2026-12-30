pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::GraveCreatureEnteredThisTurn),
        &[
            Instruction::ExileAndCopyNightmare,
            Instruction::ExileOtherNightmares,
        ],
    )],
    ..CardRules::EMPTY
};
