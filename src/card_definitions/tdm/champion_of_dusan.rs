// Directly authored from the pinned Oracle and complete XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                exile_self: true,
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Green]))
            },
            one(TargetRule::CREATURE),
            &[Instruction::PutCountersMixed {
                subject: Subject::Targets,
                amounts: &[(CounterKind::PlusOne, 1), (CounterKind::Trample, 1)],
            }],
        )
    }],
    keywords: Keywords::TRAMPLE,
    ..CardRules::EMPTY
};
