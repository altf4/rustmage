pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                remove: Some((None, 1)),
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::White]))
            },
            &[Instruction::draw(1)],
        )
    }],
    enters: Counters {
        plus_one: 0,
        minus_one: 1,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    ..CardRules::EMPTY
};
