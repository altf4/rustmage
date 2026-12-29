pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana_and_tap(generic(1)).with_self_sacrifice(),
        one(TargetRule::in_your_graveyard(INSTANT_OR_SORCERY)),
        &[Instruction::RETURN_TO_HAND],
    )],
    ..CardRules::EMPTY
};
