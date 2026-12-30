pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 6),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Single(TargetSpec {
            min: 0,
            ..TargetSpec::one(TargetRule::PLAYER)
        }),
        program: &[Instruction::SetPlayersLife {
            players: PlayerSet::Targeted,
            value: ResolvedStatValue::StartingLifeFraction(LifeFraction::HalfRoundedDown),
        }],
    }],
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::SacrificeForGenericReductionBy(2),
            filter: SacrificeFilter::CREATURE,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
