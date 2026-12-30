pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana_and_tap(generic(2)).with_self_sacrifice(),
        one(TargetRule::in_your_graveyard(INSTANT_OR_SORCERY)),
        &[Instruction::RETURN_TO_HAND],
    )],
    ..CardRules::EMPTY
};
