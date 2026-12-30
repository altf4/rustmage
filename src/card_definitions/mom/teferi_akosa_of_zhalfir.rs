pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[
                Instruction::draw(2),
                Instruction::DiscardOneMatchingOr {
                    filter: SearchFilter::Creature,
                    otherwise: 2,
                },
            ],
        ),
        ActivatedAbility::loyalty(
            -2,
            TargetPlan::NONE,
            &[Instruction::CreateEmblem(Card::from_catalogue_id(6081))],
        ),
        ActivatedAbility::loyalty(
            -3,
            TargetPlan::NONE,
            &[
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::TapAnyUntappedPermanents,
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter::CREATURE,
                    amount: AmountValue::Fixed(0),
                    optional_skip: None,
                },
                Instruction::ReflexiveWithTargetLimit {
                    ability: 0,
                    limit: AmountValue::MovedCount,
                },
            ],
        ),
    ],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: one(TargetRule::ManaValueAtMost {
            base: &TargetRule::Object(ObjectTarget {
                nonland: true,
                ..ObjectTarget::OPPONENTS
            }),
            amount: AmountValue::ReflexiveTargetLimit,
            maximum: None,
        }),
        program: &[Instruction::ShuffleTargetIntoLibrary],
    }],
    ..CardRules::EMPTY
};
