// Directly authored from the pinned Oracle and complete XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                exile_self: true,
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black]))
            },
            one(TargetRule::CREATURE),
            &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::Lifelink,
                1,
            )],
        )
    }],
    keywords: Keywords::LIFELINK,
    ..CardRules::EMPTY
};
