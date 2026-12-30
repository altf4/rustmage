pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::grow_group(
            BattlefieldGroup::OTHER_CREATURES,
            -2,
            -2,
        )]),
        TriggeredAbility::untargeted(
            TriggerCondition::BattlefieldDeparture(DepartureRule::OTHER_CREATURE_DIES),
            &[Instruction::PutPlayerCountersScaled {
                players: PlayerSet::Controller,
                kind: PlayerCounterKind::Energy,
                amount: AmountValue::Fixed(1),
            }],
        ),
    ],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Black])),
        one(TargetRule::graveyard(CREATURE_KIND, TargetRelation::Any)),
        &[
            Instruction::ActivationPlayerCounterCost(PlayerCounterCost {
                kind: PlayerCounterKind::Energy,
                amount: 4,
            }),
            Instruction::return_targets(ReturnSpec::YOUR_CONTROL.tapped()),
        ],
    )],
    ..CardRules::EMPTY
};
