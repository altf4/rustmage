pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    extras: &CardExtras {
        x_symbols: 1,
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::ChosenX(CounterKind::PlusOne),
        }],
        morph: Some(MorphSpec {
            mana: ManaCost::with_symbols(3, &[ChoiceColor::Green; 2]),
            megamorph: false,
        }),
        as_turned_face_up_counters: &[(CounterKind::PlusOne, TurnUpCounterAmount::Fixed(5))],
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::on_departure(
        DepartureRule {
            subject: DepartureSubject::SelfOnly,
            ..DepartureRule::DIES
        },
        &[Instruction::CreateTokens {
            players: PlayerSet::Controller,
            token: Card::from_catalogue_id(19315),
            amount: AmountValue::DepartureCounterCount(CounterKind::PlusOne),
            tapped: false,
        }],
    )],
    ..CardRules::EMPTY
};
