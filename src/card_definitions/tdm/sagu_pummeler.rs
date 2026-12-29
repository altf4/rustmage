// Directly authored from the complete pinned Oracle and XMage Renew implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                exile_self: true,
                ..ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::Green]))
            },
            one(TargetRule::CREATURE),
            &[Instruction::PutCountersMixed {
                subject: Subject::Targets,
                amounts: &[(CounterKind::PlusOne, 2), (CounterKind::Reach, 1)],
            }],
        )
    }],
    keywords: Keywords::REACH,
    ..CardRules::EMPTY
};
