pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    activated: &[ActivatedAbility {
        once_per_turn: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter::FOOD)),
                ..ActivationCost::mana(generic(1))
            },
            &[Instruction::grow(Subject::Source, 2, 2)],
        )
    }],
    extras: &CardExtras {
        adventure_identity: Some("Hollow Scavenger // Bakery Raid"),
        adventure_spell: Some(Card(5197)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
