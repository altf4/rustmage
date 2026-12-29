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
        TriggeredAbility {
            condition: TriggerCondition::Ward,
            targets: TargetPlan::NONE,
            program: &[Instruction::counter_unless_pay(CounterSubject::Related, 2)],
        },
        TriggeredAbility {
            condition: TriggerCondition::InterveningIf {
                guard: StepGuard::SourceUntapped,
                event: &TriggerCondition::EACH_BEGINNING_OF_COMBAT,
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MayPayCostsFor {
                    players: PlayerSet::Opponent,
                    costs: &[TAP_CREATURE],
                    skip: 2,
                },
                Instruction::Tap(Subject::Source),
                Instruction::create_tokens(Card::from_catalogue_id(7232), 1),
            ],
        },
    ],
    ..CardRules::EMPTY
};
