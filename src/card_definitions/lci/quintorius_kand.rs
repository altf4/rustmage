// Complete Oracle and pinned XMage behavior; see paired provenance.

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
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::create_tokens(Card(5472), 1)],
        ),
        ActivatedAbility::loyalty(
            -3,
            TargetPlan::NONE,
            &[Instruction::Discover(AmountValue::Fixed(4))],
        ),
        ActivatedAbility::loyalty(
            -6,
            TargetPlan::up_to(usize::MAX, TargetRule::in_your_graveyard(0)),
            &[
                Instruction::ExileTargetsPlay { next_turn: false },
                Instruction::add_mana(ManaUnit::Colored(ChoiceColor::Red), AmountValue::MovedCount),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
