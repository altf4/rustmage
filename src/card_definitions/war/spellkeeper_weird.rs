pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            sacrifice: true,
            ..ActivationCost::mana(generic(2))
        },
        one(TargetRule::in_your_graveyard(INSTANT_OR_SORCERY)),
        &[Instruction::RETURN_TO_HAND],
    )],
    ..CardRules::EMPTY
};
