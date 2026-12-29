pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::CardDrawn {
            relation: CastRelation::You,
            ordinal: None,
        },
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::Loyalty,
            1,
        )],
    )],
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(ActivationCost::loyalty(0), &[Instruction::draw(1)])
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(-2),
                &[Instruction::create_tokens(Card(6968), 1)],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::loyalty(-12),
                one(TargetRule::OPPONENT),
                &[
                    Instruction::ChooseObjects {
                        kind: EffectChoiceKind::ReturnToHand,
                        players: PlayerSet::Targeted,
                        filter: SacrificeFilter::ANY,
                        amount: AmountValue::Fixed(1),
                        optional_skip: None,
                    },
                    Instruction::ShuffleControlledNonlandsIntoOwnersLibraries(PlayerSet::Targeted),
                ],
            )
        },
    ],
    ..CardRules::EMPTY
};
