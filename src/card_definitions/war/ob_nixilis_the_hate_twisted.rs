// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            loyalty: Some(-2),
            ..ActivationCost::ZERO
        },
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cycling: false,
        exhaust: false,
        targets: one(TargetRule::CREATURE),
        program: &[
            Instruction::Destroy,
            Instruction::Draw(PlayerSet::TargetController, AmountValue::Fixed(2)),
        ],
        sorcery: true,
        once_per_turn: false,
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CardDrawn {
            relation: CastRelation::Opponent,
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::damage_players(PlayerSet::DrawingPlayer, 1)],
    }],
    ..CardRules::EMPTY
};
