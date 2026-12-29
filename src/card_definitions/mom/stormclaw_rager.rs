const ACTIVATION: ActivatedAbility = ActivatedAbility {
    sorcery: true,
    ..ActivatedAbility::untargeted(ActivationCost::ZERO, &[])
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                kinds: CREATURE_KIND | ARTIFACT_KIND,
                ..SacrificeFilter::OTHER_CREATURE
            })),
            ..ActivationCost::mana(generic(1))
        },
        program: &[
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
            Instruction::draw(1),
        ],
        ..ACTIVATION
    }],
    ..CardRules::EMPTY
};
