pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[
            Instruction::RequirePlayersAttacksThisTurn(PlayerSet::Targeted),
            Instruction::PreventKindsUntapInTargetPlayersNextStep(CREATURE_KIND),
        ],
    ),
    activated: &[ActivatedAbility::cycling(generic(2))],
    ..CardRules::EMPTY
};
