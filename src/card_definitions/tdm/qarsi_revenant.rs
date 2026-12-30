// Source-audited direct typed definition; see the paired provenance record.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING
        .union(Keywords::DEATHTOUCH)
        .union(Keywords::LIFELINK),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                exile_self: true,
                ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Black]))
            },
            one(TargetRule::CREATURE),
            &[Instruction::PutCountersMixed {
                subject: Subject::Targets,
                amounts: &[
                    (CounterKind::Flying, 1),
                    (CounterKind::Deathtouch, 1),
                    (CounterKind::Lifelink, 1),
                ],
            }],
        )
    }],
    ..CardRules::EMPTY
};
