pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 5),
    keywords: Keywords::REACH,
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                sacrifice: true,
                ..ActivationCost::mana(generic(2))
            },
            one(TargetRule::in_your_graveyard(INSTANT_OR_SORCERY)),
            &[Instruction::RETURN_TO_HAND],
        )
    }],
    ..CardRules::EMPTY
};
