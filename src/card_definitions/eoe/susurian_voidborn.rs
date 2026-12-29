pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            kinds: CREATURE_KIND | ARTIFACT_KIND,
            relation: CastRelation::You,
            subject: DepartureSubject::SelfOrOtherMatching,
            ..DepartureRule::DIES
        }),
        targets: one(TargetRule::OPPONENT),
        program: &[
            Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(1)),
            Instruction::gain_life(1),
        ],
    }],
    extras: &CardExtras {
        warp: Some(&WarpSpec::fixed(ManaCost::with_symbols(
            0,
            &[ChoiceColor::Black],
        ))),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
