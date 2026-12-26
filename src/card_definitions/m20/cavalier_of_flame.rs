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
        program: &[Instruction::BoostControlledPermanents {
            filter: ControlledPermanentFilter {
                all_kinds: 1,
                ..ControlledPermanentFilter::ANY
            },
            stats: Stats {
                power: 1,
                toughness: 0,
            },
            keywords: Keywords::HASTE,
        }],
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: false,
    }],
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::DiscardAnyDraw {
                players: PlayerSet::Controller,
                bonus: 0,
                required_all: false,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: TargetPlan::NONE,
            program: &[Instruction::DamagePlayersAndPermanents {
                players: PlayerSet::Opponent,
                permanent_controllers: PlayerSet::Opponent,
                kinds: PLANESWALKER_KIND,
                amount: AmountValue::Stat(StatValue::Count(LANDS_IN_GRAVEYARD)),
            }],
        },
    ],
    ..CardRules::EMPTY
};
