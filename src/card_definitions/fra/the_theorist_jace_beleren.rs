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
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::create_tokens(Card(5464), 1)],
        ),
        ActivatedAbility::loyalty(
            -2,
            TargetPlan::up_to(
                1,
                TargetRule::opposing_permanent(CREATURE_KIND | ARTIFACT_KIND),
            ),
            &[Instruction::RETURN_TO_HAND],
        ),
        ActivatedAbility::loyalty(
            -6,
            TargetPlan::NONE,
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
        ),
    ],
    ..CardRules::EMPTY
};
