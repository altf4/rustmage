// Complete Oracle and pinned XMage behavior; see paired provenance.
const fn loyalty(amount: i32) -> ActivationCost {
    ActivationCost {
        loyalty: Some(amount),
        ..ActivationCost::ZERO
    }
}
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::CastFromExile(&TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Any,
            ordinal: None,
        }),
        &[
            Instruction::damage_players(PlayerSet::Opponent, 2),
            Instruction::gain_life(2),
        ],
    )],
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(loyalty(1), &[Instruction::create_tokens(Card(5472), 1)])
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                loyalty(-3),
                &[Instruction::Discover(AmountValue::Fixed(4))],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                loyalty(-6),
                TargetPlan::up_to(usize::MAX, TargetRule::in_your_graveyard(0)),
                &[
                    Instruction::ExileTargetsPlay { next_turn: false },
                    Instruction::AddManaScaled {
                        color: ChoiceColor::Red,
                        amount: AmountValue::MovedCount,
                    },
                ],
            )
        },
    ],
    ..CardRules::EMPTY
};
