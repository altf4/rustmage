// Direct typed behavior from the pinned Oracle and complete XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::BlightCost(1),
                filter: SacrificeFilter::CREATURE,
            }),
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Red]))
        },
        &[Instruction::damage_players(PlayerSet::Opponent, 2)],
    )],
    ..CardRules::EMPTY
};
