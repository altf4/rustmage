// Source-audited direct typed definition; see the paired provenance record.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::When {
            guard: StepGuard::YourTurn,
            event: &TriggerCondition::CardsLeaveGraveyard(0),
        },
        &[Instruction::create_tokens(Card(5302), 1)],
    )],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                exile_self: true,
                ..ActivationCost::mana(ManaCost::with_symbols(
                    2,
                    &[ChoiceColor::Blue, ChoiceColor::Black, ChoiceColor::Green],
                ))
            },
            one(TargetRule::CREATURE),
            &[Instruction::PutCountersMixed {
                subject: Subject::Targets,
                amounts: &[(CounterKind::PlusOne, 2), (CounterKind::Flying, 1)],
            }],
        )
    }],
    ..CardRules::EMPTY
};
