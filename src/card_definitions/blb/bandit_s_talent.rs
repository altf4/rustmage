const SMALL_HAND: StepGuard = StepGuard::at_most(StatValue::OpponentHandSize, 1);
const NONLAND: SacrificeFilter = SacrificeFilter {
    nonland: true,
    ..SacrificeFilter::ANY
};
const LEVEL_TWO: ActivatedAbility = ActivatedAbility {
    guard: ActivationGuard::ClassLevelExactly(1),
    sorcery: true,
    ..ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Black])),
        &[Instruction::GainClassLevel(2)],
    )
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::Discard,
                players: PlayerSet::Opponent,
                filter: NONLAND,
                amount: AmountValue::Fixed(1),
                optional_skip: Some(1),
            },
            Instruction::Skip(1),
            Instruction::discard_from(PlayerSet::Opponent, AmountValue::Fixed(2)),
        ]),
        TriggeredAbility::untargeted(
            TriggerCondition::When {
                guard: StepGuard::ClassLevelAtLeast(2),
                event: &TriggerCondition::InterveningIf {
                    guard: SMALL_HAND,
                    event: &TriggerCondition::OPPONENT_UPKEEP,
                },
            },
            &[Instruction::LoseLife(
                PlayerSet::Opponent,
                AmountValue::Fixed(2),
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::When {
                guard: StepGuard::ClassLevelAtLeast(3),
                event: &TriggerCondition::AtStep {
                    step: TriggerStep::Draw,
                    relation: CastRelation::You,
                },
            },
            &[
                Instruction::If {
                    guard: SMALL_HAND,
                    skip: 1,
                },
                Instruction::draw(1),
            ],
        ),
    ],
    activated: &[
        LEVEL_TWO,
        ActivatedAbility {
            guard: ActivationGuard::ClassLevelExactly(2),
            cost: ActivationCost {
                generic: 3,
                ..LEVEL_TWO.cost
            },
            program: &[Instruction::GainClassLevel(3)],
            ..LEVEL_TWO
        },
    ],
    ..CardRules::EMPTY
};
