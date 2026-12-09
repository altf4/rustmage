const PAIR: MeldPair = MeldPair {
    source: Card::from_catalogue_id(6915),
    partner: Card::from_catalogue_id(6695),
    combined: Card::from_catalogue_id(6914),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::REACH,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::LandCardsEnterYourGraveyard,
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 2)],
        },
        TriggeredAbility {
            condition: TriggerCondition::InterveningIf {
                guard: StepGuard::OwnSourceAndNamedPermanent {
                    partner: PAIR.partner,
                    kind: rustmage_core::PermanentType::Land,
                },
                event: &TriggerCondition::AtStep {
                    step: TriggerStep::Upkeep,
                    relation: CastRelation::You,
                    guard: StepGuard::Expression {
                        value: StatValue::Count(CountFilter {
                            zone: CountZone::Graveyard,
                            relation: 0,
                            kind: 2,
                            exclude: 0,
                            subtype: None,
                            basic: false,
                            other: false,
                            cards_only: true,
                        }),
                        minimum: Some(4),
                        maximum: None,
                    },
                },
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::MeldIfOwned(
                PAIR,
                MeldCondition::OwnedPair(rustmage_core::PermanentType::Land),
            )],
        },
    ],
    ..CardRules::EMPTY
};
