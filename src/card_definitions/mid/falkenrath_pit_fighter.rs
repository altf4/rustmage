pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::at_least(StatValue::OpponentLostLifeThisTurn, 1),
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::SacrificeAndDiscardCard,
                    filter: SacrificeFilter {
                        subtype: Some("Vampire"),
                        ..SacrificeFilter::ANY
                    },
                }),
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Red]))
            },
            &[Instruction::draw(2)],
        )
    }],
    ..CardRules::EMPTY
};
