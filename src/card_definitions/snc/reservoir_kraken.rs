const TAP_CREATURE: ResolutionCost = ResolutionCost {
    objects: Some(ResolutionObjectCost {
        cost: AdditionalCost {
            kind: EffectChoiceKind::TapPermanents(1),
            filter: SacrificeFilter::CREATURE,
        },
        count: 1,
    }),
    ..ResolutionCost::FREE
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::TRAMPLE,
    triggers: &[
        TriggeredAbility::ward::<2>(),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::SourceUntapped,
                event: &TriggerCondition::EACH_BEGINNING_OF_COMBAT,
            },
            &[
                Instruction::MayPayCostsFor {
                    players: PlayerSet::Opponent,
                    costs: &[TAP_CREATURE],
                    skip: 2,
                },
                Instruction::Tap(Subject::Source),
                Instruction::create_tokens(Card::from_catalogue_id(7232), 1),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
