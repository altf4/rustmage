const RECOVER: SearchFilter = SearchFilter::AnyOf(&[
    SearchFilter::Kinds(PLANESWALKER_KIND),
    SearchFilter::AllOf(&[SearchFilter::Creature, SearchFilter::NonSubtype("Avatar")]),
]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfEntersOrAttacks,
            &[
                Instruction::mill(PlayerSet::Controller, 4),
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::ReturnGraveyardToHandMatching(RECOVER),
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter::ANY,
                    amount: AmountValue::Fixed(1),
                    optional_skip: Some(0),
                },
            ],
        ),
        ImpendingSpec::END_STEP,
    ],
    extras: &CardExtras {
        impending: Some(ImpendingSpec {
            cost: ManaCost::with_symbols(1, &[ChoiceColor::Black]),
            time_counters: 5,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
