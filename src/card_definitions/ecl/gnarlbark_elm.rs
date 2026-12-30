pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                remove: Some((None, 2)),
                ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Black]))
            },
            one(TargetRule::CREATURE),
            &[Instruction::grow(Subject::Targets, -2, -2)],
        )
    }],
    enters: Counters {
        plus_one: 0,
        minus_one: 2,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    ..CardRules::EMPTY
};
