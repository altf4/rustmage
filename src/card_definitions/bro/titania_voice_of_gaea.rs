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
            program: &[Instruction::gain_life(2)],
        },
        TriggeredAbility {
            condition: TriggerCondition::InterveningIf {
                guard: StepGuard::OwnSourceAndNamedPermanent {
                    partner: PAIR.partner,
                    kind: rustmage_core::PermanentType::Land,
                },
                event: &TriggerCondition::InterveningIf {
                    guard: StepGuard::Expression {
                        value: StatValue::Count(CountFilter::in_your_graveyard(2)),
                        minimum: Some(4),
                        maximum: None,
                    },
                    event: &TriggerCondition::YOUR_UPKEEP,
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
