// Direct typed behavior from the paired Oracle and pinned XMage sources.
const PAIR: MeldPair = MeldPair {
    source: Card(4846),
    partner: Card(1443),
    combined: Card(3344),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[
        TriggeredAbility::enters(&[
            Instruction::mill(PlayerSet::Controller, 2),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ReturnGraveyardToHand {
                    kinds: PERMANENT_KINDS,
                },
                players: PlayerSet::Controller,
                filter: SacrificeFilter::ANY,
                amount: AmountValue::Fixed(1),
                optional_skip: None,
            },
        ]),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::OwnSourceAndNamedCreature(PAIR.partner),
                event: &TriggerCondition::YOUR_FIRST_MAIN,
            },
            &[
                Instruction::may_pay(
                    &[ResolutionCost::mana(ManaCost::with_symbols(
                        3,
                        &[ChoiceColor::Black, ChoiceColor::Green],
                    ))],
                    1,
                ),
                Instruction::Meld(PAIR),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
