// Pinned Oracle and XMage rules; gated pending integration and review.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::AtStep {
            step: TriggerStep::Draw,
            relation: CastRelation::Opponent,
        },
        &[Instruction::draw(1)],
    )],
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(1),
                &[Instruction::create_tokens(Card(5464), 1)],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::loyalty(-2),
                TargetPlan::up_to(
                    1,
                    TargetRule::opposing_permanent(CREATURE_KIND | ARTIFACT_KIND),
                ),
                &[Instruction::RETURN_TO_HAND],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(-6),
                &[
                    Instruction::draw(3),
                    Instruction::affect_group(
                        BattlefieldGroup::YOUR_CREATURES,
                        BattlefieldGroupEffect::AddCounters {
                            kind: CounterKind::PlusOne,
                            amount: AmountValue::Stat(StatValue::ControllerHandSize),
                            remember: false,
                        },
                    ),
                ],
            )
        },
    ],
    ..CardRules::EMPTY
};
