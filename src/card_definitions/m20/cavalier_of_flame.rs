const LANDS_IN_GRAVEYARD: CountFilter = CountFilter {
    zone: CountZone::Graveyard,
    relation: 0,
    kind: 2,
    exclude: 0,
    subtype: None,
    basic: false,
    other: false,
    cards_only: true,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 5),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            colored: [0, 0, 0, 1, 0, 0],
            generic: 1,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::affect_group(
            BattlefieldGroup::YOUR_CREATURES,
            BattlefieldGroupEffect::Modify {
                power: 1,
                toughness: 0,
                amount: AmountValue::Fixed(1),
                keywords: Keywords::HASTE,
            },
        )],
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: false,
    }],
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::DiscardThenDraw {
                players: PlayerSet::Controller,
                count: DiscardCount::Any,
                bonus: 0,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: TargetPlan::NONE,
            program: &[Instruction::affect_group(
                BattlefieldGroup::ControlledBy {
                    players: PlayerSet::Opponent,
                    kinds: PLANESWALKER_KIND,
                },
                BattlefieldGroupEffect::Damage {
                    amount: AmountValue::Stat(StatValue::Count(LANDS_IN_GRAVEYARD)),
                    players: GroupDamagePlayers::BeforePermanents(PlayerSet::Opponent),
                    target_amount: 0,
                },
            )],
        },
    ],
    ..CardRules::EMPTY
};
