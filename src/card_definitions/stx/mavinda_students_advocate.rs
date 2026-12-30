pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility {
        once_per_turn: true,
        ..ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost::ZERO),
            one(TargetRule::in_your_graveyard(INSTANT_OR_SORCERY)),
            &[Instruction::GrantTargetedGraveyardCastUnlessOwnCreature { increase: 8 }],
        )
    }],
    ..CardRules::EMPTY
};
