pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        read_ahead: true,
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &[Instruction::create_tokens(Card::from_catalogue_id(6980), 1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 2 },
            &[
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::TapAnyUntappedPermanents,
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter::ARTIFACT,
                    amount: AmountValue::Fixed(0),
                    optional_skip: None,
                },
                Instruction::ReflexiveWithTargetLimit {
                    ability: 3,
                    limit: AmountValue::MovedCount,
                },
            ],
        ),
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::up_to(1, TargetRule::your_permanent(ARTIFACT_KIND)),
            program: &[Instruction::animate(
                Subject::Targets,
                &AnimationSpec {
                    artifact: true,
                    creature_types: AnimationCreatureTypes::Unchanged,
                    base: Some((4, 4)),
                    keywords: Keywords::NONE,
                    duration: AnimationDuration::EndOfTurn,
                },
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::CREATURE_OR_PLANESWALKER),
            program: &[Instruction::damage_amount(
                AmountValue::ReflexiveTargetLimit,
            )],
        },
    ],
    ..CardRules::EMPTY
};
