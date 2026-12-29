const PRODUCED: Mana = [0, 0, 0, 1, 0, 2];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::ReturnToHand,
                    filter: SacrificeFilter {
                        source_only: true,
                        ..SacrificeFilter::CREATURE
                    },
                }),
                ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Red]))
            },
            &[Instruction::AddMana(ManaProduction::Fixed(PRODUCED))],
        )
    }],
    ..CardRules::EMPTY
};
