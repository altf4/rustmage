// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost::loyalty(-2),
            one(TargetRule::CREATURE),
            &[
                Instruction::DESTROY,
                Instruction::Draw(PlayerSet::TargetController, AmountValue::Fixed(2)),
            ],
        )
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::CardDrawn {
            relation: CastRelation::Opponent,
            ordinal: None,
        },
        &[Instruction::damage_players(PlayerSet::DrawingPlayer, 1)],
    )],
    ..CardRules::EMPTY
};
