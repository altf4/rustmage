const ACTIVATION: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::REACH.union(Keywords::DEATHTOUCH),
    activated: &[ActivatedAbility {
        cost: ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Green])),
        program: &[Instruction::put_counters(
            Subject::Source,
            CounterKind::PlusOne,
            1,
        )],
        ..ACTIVATION
    }],
    ..CardRules::EMPTY
};
