pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 2,
            colored: [2, 0, 0, 0, 0, 0],
            mana_component: true,
            tap: true,
            exile_self: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::RememberPermanents {
                    require_battlefield_source: false,
                },
                players: PlayerSet::Each,
                filter: SacrificeFilter::LAND,
                amount: AmountValue::Fixed(6),
                optional_skip: None,
            },
            Instruction::DestroyPermanentsExceptRemembered,
        ],
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        sorcery: true,
        exhaust: false,
        once_per_turn: false,
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            subject: DepartureSubject::SelfOnly,
            destinations: &[crate::engine::Zone::Exile],
            ..DepartureRule::ANY
        }),
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayPayMana {
                cost: ManaCost {
                    generic: 2,
                    colored: [0, 0, 0, 0, 0, 0],
                },
                skip: 1,
            },
            Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::Kinds(PLANESWALKER_KIND),
                1,
            )),
        ],
    }],
    ..CardRules::EMPTY
};
