pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING.union(Keywords::TRAMPLE),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::ZERO),
        &[Instruction::grow(Subject::Source, 2, 2)],
    )],
    extras: &CardExtras {
        snow: true,
        activation_snow_costs: &[(0, 2)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
